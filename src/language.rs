//! Connects the code editor in the browser with rust-analyzer.

use std::process::Stdio;

use axum::extract::ws::{Message, WebSocket};
use futures_util::{SinkExt, StreamExt};
use tokio::{
    io::{self, AsyncBufRead, AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    process::Command,
};

use crate::project;

/// Passes messages on until one side is gone. Each connection has its own rust-analyzer, which ends with it.
pub async fn connect(socket: WebSocket) {
    if let Err(error) = relay(socket).await {
        eprintln!("rust-analyzer: {error}");
    }
}

async fn relay(socket: WebSocket) -> io::Result<()> {
    let dir = project::dir().map_err(io::Error::other)?;
    let mut server = Command::new("rust-analyzer")
        .current_dir(dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()?;
    let mut input = server.stdin.take().expect("stdin is piped");
    let mut output = BufReader::new(server.stdout.take().expect("stdout is piped"));
    let (mut to_browser, mut from_browser) = socket.split();

    let requests = async {
        while let Some(Ok(message)) = from_browser.next().await {
            if let Message::Text(text) = message {
                let header = format!("Content-Length: {}\r\n\r\n", text.len());
                input.write_all(header.as_bytes()).await?;
                input.write_all(text.as_bytes()).await?;
                input.flush().await?;
            }
        }
        io::Result::Ok(())
    };
    let answers = async {
        while let Some(text) = read_message(&mut output).await? {
            if to_browser.send(Message::Text(text.into())).await.is_err() {
                break;
            }
        }
        io::Result::Ok(())
    };
    tokio::select! {
        result = requests => result,
        result = answers => result,
    }
}

/// `None` at the end.
async fn read_message(output: &mut (impl AsyncBufRead + Unpin)) -> io::Result<Option<String>> {
    let mut length = 0;
    loop {
        let mut line = String::new();
        if output.read_line(&mut line).await? == 0 {
            return Ok(None);
        }
        match line.trim().split_once(':') {
            Some((name, value)) if name.eq_ignore_ascii_case("content-length") => {
                length = value.trim().parse().map_err(io::Error::other)?;
            }
            Some(_) => {}
            None => break,
        }
    }
    let mut text = vec![0; length];
    output.read_exact(&mut text).await?;
    String::from_utf8(text).map(Some).map_err(io::Error::other)
}
