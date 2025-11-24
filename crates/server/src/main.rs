use foxengine_server::GameServer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use std::net::SocketAddr;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize logging
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "foxengine=debug,foxengine_network=trace,foxengine_protocol=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Print banner
    print_banner();

    // Create and run server
    let server = GameServer::new();
    let addr: SocketAddr = "0.0.0.0:19132".parse()?;
    server.run(addr).await?;

    Ok(())
}

fn print_banner() {
    println!(r#"
    ╔═══════════════════════════════════════════════════╗
    ║                                                   ║
    ║           FoxEngine Bedrock Server                ║
    ║              High-Performance Edition             ║
    ║                                                   ║
    ║     Protocol: 860 | Version: 1.21.124             ║
    ║                                                   ║
    ╚═══════════════════════════════════════════════════╝
    "#);
}
