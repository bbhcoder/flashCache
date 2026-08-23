use tokio::net::TcpStream;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use std::io::{self, Write};
use std::env;

fn parse_input(input: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;

    for c in input.trim().chars() {
        if c == '"' { in_quotes = !in_quotes; } 
        else if c.is_whitespace() && !in_quotes {
            if !current.is_empty() { parts.push(current.clone()); current.clear(); }
        } else { current.push(c); }
    }
    if !current.is_empty() { parts.push(current); }
    parts
}

#[tokio::main]
async fn main() -> io::Result<()> {
    // دریافت پورت از ترمینال
    let args: Vec<String> = env::args().collect();
    let port = if args.len() > 1 { &args[1] } else { "6379" };
    let address = format!("127.0.0.1:{}", port);

    println!("⚡ Welcome to Flash Cache CLI");
    println!("🔗 Connecting to {}...", address);
    println!("Type your commands, or 'exit' to quit.\n");
    
    let mut stream = TcpStream::connect(&address).await?;
    let stdin = io::stdin();
    let mut input = String::new();

    loop {
        print!("flash> ");
        io::stdout().flush()?;
        input.clear();
        stdin.read_line(&mut input)?;
        
        let command = input.trim();
        if command.is_empty() { continue; }
        if command.eq_ignore_ascii_case("exit") { break; }

        let parts = parse_input(command);
        let mut resp = format!("*{}\r\n", parts.len());
        for part in parts { resp.push_str(&format!("${}\r\n{}\r\n", part.len(), part)); }

        stream.write_all(resp.as_bytes()).await?;
        let mut buffer = vec![0; 8192];
        let n = stream.read(&mut buffer).await?;
        if n == 0 { break; }
        
        let response_str = String::from_utf8_lossy(&buffer[..n]);
        let display = response_str.trim().strip_prefix('+')
            .unwrap_or_else(|| response_str.trim().strip_prefix('-').unwrap_or(response_str.trim()));
        println!("{}", display);
    }
    Ok(())
}