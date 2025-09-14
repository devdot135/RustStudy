use anyhow::Result;
use clap::Parser;

/// Simple CLI to greet the world
#[derive(Parser, Debug)]
#[command(name = "hello", version, about = "Say hello with Rust", long_about = None)]
struct Cli {
    /// Your name
    #[arg(short, long, default_value = "Rustacean")]
    name: String,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    println!("Hello, {}!", cli.name);
    Ok(())
}
