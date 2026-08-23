use core::types::Command;
use core::error::{FlashError, Result};
use storage::{DbState, Permission};
use crate::{context::Context, auth_guard::require_permission, replication::forward_to_replica};
use std::time::{Instant, Duration};

fn check_route(state: &DbState, routing_key: &str) -> Result<(bool, String)> {
    let cluster = state.cluster.read().unwrap();
    let (primary, replica) = cluster.get_route(routing_key);
    if cluster.me == primary { return Ok((true, replica)); }
    if cluster.me == replica { return Ok((false, primary)); }
    Err(FlashError::InvalidProtocol(format!("MOVED {}", primary)))
}

fn trigger_replica(is_primary: bool, replica: String, cmd: &Command) {
    if is_primary {
        let c = cmd.clone();
        tokio::spawn(async move { forward_to_replica(replica, c).await; });
    }
}

pub fn execute(cmd: Command, state: &DbState, ctx: &mut Context) -> Result<String> {
    state.inc_req();
    let cmd_name = cmd.name.to_uppercase();
    // اگر دستور دیتا را تغییر می‌دهد، در AOF ثبتش کن
    if matches!(cmd_name.as_str(), "SET" | "EXPIRE" | "GSET" | "GDEL") {
        state.aof.append(&cmd_name, &cmd.args);
    }
    match cmd.name.to_uppercase().as_str() {
        "PING" => Ok("PONG".to_string()),
        "COMMAND" => Ok("OK".to_string()),
        "AUTH" => {
            if cmd.args.is_empty() { return Err(FlashError::InvalidProtocol("ERR syntax".into())); }
            ctx.login(cmd.args[0].clone()); Ok("OK".to_string())
        }
        "PROJECT" => {
            if cmd.args.is_empty() || cmd.args[0].eq_ignore_ascii_case("reset") {
                ctx.project = None; return Ok("OK".to_string());
            }
            ctx.set_project(cmd.args[0].clone()); Ok("OK".to_string())
        }
        "SET" => {
            if cmd.args.len() < 2 { return Err(FlashError::InvalidProtocol("ERR".into())); }
            let key = ctx.wrap_key(&cmd.args[0]);
            let (is_primary, rep) = check_route(state, &key)?;
            require_permission(state, ctx, &key, Permission::Write)?;
            let ttl = if cmd.args.len() >= 4 { cmd.args[3].parse::<u64>().ok().map(|s| s * 1000) } else { None };
            state.get_shard(&key).write().unwrap().set(key.clone(), cmd.args[1].clone(), ttl, None);
            trigger_replica(is_primary, rep, &cmd);
            Ok("OK".to_string())
        }
       "GET" => {
            if cmd.args.is_empty() { return Err(FlashError::InvalidProtocol("ERR".into())); }
            let key = ctx.wrap_key(&cmd.args[0]);
            check_route(state, &key)?;
            require_permission(state, ctx, &key, Permission::Read)?;
            match state.get_shard(&key).write().unwrap().get(&key) {
                Some(val) => Ok(val), None => Ok("(nil)".to_string()),
            }
        }
        "EXPIRE" => {
            if cmd.args.len() < 2 { return Err(FlashError::InvalidProtocol("ERR syntax".into())); }
            let key = ctx.wrap_key(&cmd.args[0]);
            check_route(state, &key)?;
            let seconds = cmd.args[1].parse().unwrap_or(0);
            require_permission(state, ctx, &key, Permission::Write)?;
            if let Some(val) = state.get_shard(&key).write().unwrap().data.get_mut(&key) {
                val.expires_at = Some(Instant::now() + Duration::from_secs(seconds));
                Ok("1".to_string())
            } else { Ok("0".to_string()) }
        }
        "GSET" => {
            let group = ctx.wrap_group(&cmd.args[2]);
            let (is_primary, rep) = check_route(state, &group)?;
            let key = ctx.wrap_key(&cmd.args[0]);
            require_permission(state, ctx, &key, Permission::Write)?;
            state.get_shard(&key).write().unwrap().set(key.clone(), cmd.args[1].clone(), None, Some(group));
            trigger_replica(is_primary, rep, &cmd);
            Ok("OK".to_string())
        }
        "GKEYS" => {
            if cmd.args.is_empty() { return Err(FlashError::InvalidProtocol("ERR syntax".into())); }
            if ctx.username.is_none() { return Err(FlashError::InvalidProtocol("NOAUTH".into())); }
            let group = ctx.wrap_group(&cmd.args[0]);
            check_route(state, &group)?;
            let keys = state.get_group_keys(&group);
            Ok(if keys.is_empty() { "(empty)".to_string() } else { keys.join(", ") })
        }
        "GDEL" => {
            if cmd.args.is_empty() { return Err(FlashError::InvalidProtocol("ERR syntax".into())); }
            if ctx.username.is_none() { return Err(FlashError::InvalidProtocol("NOAUTH".into())); }
            let group = ctx.wrap_group(&cmd.args[0]);
            check_route(state, &group)?;
            Ok(state.delete_group(&group).to_string())
        }
        "SAVE" => {
            require_permission(state, ctx, "admin:", Permission::Admin)?;
            match state.save_to_disk() {
                Ok(_) => Ok("OK".to_string()),
                Err(e) => Err(FlashError::InvalidProtocol(format!("ERR {}", e))),
            }
        }
        "AUTOSCALE" => {
            require_permission(state, ctx, "admin:", Permission::Admin)?;
            if cmd.args.len() < 2 {
                return Err(FlashError::InvalidProtocol("ERR syntax error".into()));
            }
            
            let direction = cmd.args[0].to_uppercase();
            let value: usize = cmd.args[1].parse().map_err(|_| FlashError::InvalidProtocol("ERR invalid integer".into()))?;

            match direction.as_str() {
                "UP" => {
                    state.scale_up_threshold.store(value, std::sync::atomic::Ordering::Relaxed);
                    Ok("OK".to_string())
                },
                "DOWN" => {
                    state.scale_down_threshold.store(value, std::sync::atomic::Ordering::Relaxed);
                    Ok("OK".to_string())
                },
                _ => Err(FlashError::InvalidProtocol("ERR unknown autoscale parameter".into()))
            }
        }
        _ => Err(FlashError::InvalidProtocol(format!("ERR unknown command '{}'", cmd.name))),
    }
}