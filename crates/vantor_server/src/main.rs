use clap::Parser;
use mimalloc::MiMalloc;
use vantor_server::{ServeMode, run_server};

#[global_allocator]
static GLOBAL: MiMalloc = MiMalloc;

#[derive(Parser)]
#[command(about = "Vantor server", long_about = None)]
struct Cli {
    /// Server mode: run both HTTP and gRPC (default), HTTP only, or gRPC only
    #[arg(long, value_enum, default_value_t = ServeMode::Both)]
    mode: ServeMode,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    run_server(Cli::parse().mode).await
}
