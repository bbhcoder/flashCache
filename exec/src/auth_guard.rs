use core::error::{FlashError, Result};
use storage::{DbState, Permission};
use crate::context::Context;

/// بررسی دسترسی کاربر فعلی به یک کلید مشخص
pub fn require_permission(state: &DbState, ctx: &Context, key: &str, required: Permission) -> Result<()> {
    // 1. بررسی اینکه آیا کاربر اصلا لاگین کرده؟
    let username = match &ctx.username {
        Some(name) => name,
        None => return Err(FlashError::InvalidProtocol("NOAUTH Authentication required.".into())),
    };

    // 2. گرفتن قفل خواندن روی مدیر دسترسی‌ها
    let acl_guard = state.acl.read().unwrap();
    
    // 3. پیدا کردن کاربر
    let user = match acl_guard.get_user(username) {
        Some(u) => u,
        None => return Err(FlashError::InvalidProtocol("ERR User not found.".into())),
    };

    // 4. بررسی قوانین Prefix
    if !user.can_access(key, required) {
        return Err(FlashError::InvalidProtocol(format!(
            "NOPERM User '{}' has no {} access to key '{}'",
            username, 
            if required == Permission::Read { "READ" } else { "WRITE" },
            key
        )));
    }

    Ok(()) // دسترسی مجاز است!
}