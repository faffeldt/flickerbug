use std::{env, error::Error, sync::Arc};

use flickerbug::{store::Store, web};

const PORT: u16 = 4242;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let dir = args.next().unwrap_or_else(|| "animations".into());
    if dir.starts_with('-') {
        return Err("usage: flickerbug [animations directory] [port]".into());
    }
    let port = args.next().map_or(Ok(PORT), |port| port.parse())?;

    let store = Arc::new(Store::open(&dir)?);
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", port)).await?;
    println!("Editing {dir} at http://localhost:{port}");
    println!(
        "Connect an agent: claude mcp add --transport http flickerbug http://localhost:{port}/mcp"
    );
    axum::serve(listener, web::router(store)).await?;
    Ok(())
}
