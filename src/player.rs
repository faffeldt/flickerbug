//! Runs an animation and hands out its frames.
//!
//! Node does that with the same code as the browser, and keeps the program away from this computer.

use std::{
    fs,
    io::{self, BufRead, BufReader, ErrorKind, Read},
    process::{Child, Command, Stdio},
    sync::mpsc::{self, Receiver, SyncSender},
    thread,
    time::Duration,
};

use rgb::RGB8;
use tempfile::TempDir;

use crate::{layout::Layout, project};

pub const FRAME_MS: u32 = 20;
/// A program that runs says so more often.
const LONGEST_SILENCE: Duration = Duration::from_secs(10);
const FRAMES_AHEAD: usize = 2;
const MAX_PRINTED: usize = 100;

pub const FILES: &[(&str, &str)] = &[
    ("console.js", include_str!("player/console.js")),
    ("program.js", include_str!("player/program.js")),
    ("frames.js", include_str!("player/frames.js")),
    ("worker.js", include_str!("player/worker.js")),
];

pub struct Player {
    pub layout: Layout,
    dir: TempDir,
}

/// The frames in the order of time.
pub struct Frames {
    node: Child,
    messages: Receiver<Message>,
    left: u32,
    layout: Layout,
    /// The program had to start again on the way, because it would have taken too long to get there.
    /// Animations that remember things between frames look different then.
    pub is_fresh: bool,
    /// The last lines that the program printed so far, each with its time.
    pub printed: String,
}

enum Message {
    Layout(Layout),
    Frame(Vec<RGB8>),
    Alive,
    Fresh,
    Printed(String),
    Failed(String),
}

fn failed(error: io::Error) -> String {
    format!("the animation could not run: {error}")
}

impl Player {
    /// Fails with a message for the author if the code does not compile or shows nothing.
    pub fn new(code: &str) -> Result<Self, String> {
        let build = project::build(code)?;
        let dir = tempfile::tempdir().map_err(failed)?;
        for (file, content) in FILES {
            fs::write(dir.path().join(file), content).map_err(failed)?;
        }
        fs::write(dir.path().join("package.json"), r#"{ "type": "module" }"#).map_err(failed)?;
        fs::write(dir.path().join("program.wasm"), build.program()?).map_err(failed)?;
        let layout = start(&dir, 0, 1, 1)?.layout.clone();
        Ok(Self { layout, dir })
    }

    /// `count` frames, evenly spaced from one time to another, which is not part of it.
    pub fn play(&self, from_ms: u32, to_ms: u32, count: u32) -> Result<Frames, String> {
        start(&self.dir, from_ms, to_ms, count)
    }
}

fn start(dir: &TempDir, from_ms: u32, to_ms: u32, count: u32) -> Result<Frames, String> {
    let mut node = Command::new("node")
        .args(["frames.js", "program.wasm"])
        .args([from_ms, to_ms, count].map(|number| number.to_string()))
        .current_dir(dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| match error.kind() {
            ErrorKind::NotFound => "install Node 20 or newer to run animations".to_string(),
            _ => failed(error),
        })?;
    let output = node.stdout.take().expect("stdout is piped");
    let mut errors = node.stderr.take().expect("stderr is piped");
    let (sender, messages) = mpsc::sync_channel(FRAMES_AHEAD);
    thread::spawn(move || {
        // Fails when the program ends or nobody wants more frames.
        if receive(BufReader::new(output), &sender).is_err() {
            let mut reason = String::new();
            let _ = errors.read_to_string(&mut reason);
            let _ = sender.send(Message::Failed(reason.trim().into()));
        }
    });
    let mut frames = Frames {
        node,
        messages,
        left: count,
        layout: Layout {
            width: 0,
            height: 0,
            leds: 0,
            positions: None,
            spacing: 1.0,
            target_fps: None,
        },
        is_fresh: false,
        printed: String::new(),
    };
    match frames.next_message()? {
        Message::Layout(layout) => frames.layout = layout,
        _ => return Err("the animation did not say where its LEDs are".into()),
    }
    Ok(frames)
}

fn receive(mut output: impl BufRead, sender: &SyncSender<Message>) -> io::Result<()> {
    let send = |message| {
        sender
            .send(message)
            .map_err(|_| io::Error::from(ErrorKind::BrokenPipe))
    };
    let mut line = String::new();
    output.read_line(&mut line)?;
    let layout: Layout = serde_json::from_str(&line)?;
    let mut bytes = vec![0; layout.leds * 3];
    send(Message::Layout(layout))?;
    loop {
        let mut kind = [0];
        output.read_exact(&mut kind)?;
        send(match kind[0] {
            0 => Message::Alive,
            1 => {
                output.read_exact(&mut bytes)?;
                let leds = bytes.as_chunks().0.iter();
                Message::Frame(leds.map(|&[r, g, b]| RGB8 { r, g, b }).collect())
            }
            2 => Message::Fresh,
            _ => {
                let mut length = [0; 4];
                output.read_exact(&mut length)?;
                let mut text = vec![0; u32::from_le_bytes(length) as usize];
                output.read_exact(&mut text)?;
                Message::Printed(String::from_utf8_lossy(&text).into_owned())
            }
        })?;
    }
}

impl Frames {
    fn print(&mut self, text: &str) {
        self.printed += text;
        let lines = self.printed.lines().count();
        if lines > MAX_PRINTED {
            let kept = self.printed.lines().skip(lines - MAX_PRINTED);
            self.printed = kept.map(|line| format!("{line}\n")).collect();
        }
    }

    fn next_message(&mut self) -> Result<Message, String> {
        match self.messages.recv_timeout(LONGEST_SILENCE) {
            Ok(Message::Failed(reason)) if reason.is_empty() => {
                Err("the animation stopped without a reason".into())
            }
            Ok(Message::Failed(reason)) => Err(reason),
            Ok(message) => Ok(message),
            Err(_) => Err(format!(
                "the animation showed nothing for {} seconds: call leds.show() in the loop, \
                 and sleep_ms instead of waiting for millis",
                LONGEST_SILENCE.as_secs()
            )),
        }
    }
}

impl Iterator for Frames {
    type Item = Result<Vec<RGB8>, String>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.left == 0 {
            return None;
        }
        loop {
            match self.next_message() {
                Ok(Message::Frame(leds)) => {
                    self.left -= 1;
                    return Some(Ok(leds));
                }
                Ok(Message::Fresh) => {
                    self.is_fresh = true;
                    self.printed.clear();
                }
                Ok(Message::Printed(text)) => self.print(&text),
                Ok(_) => {}
                Err(error) => {
                    self.left = 0;
                    return Some(Err(error));
                }
            }
        }
    }
}

impl Drop for Frames {
    fn drop(&mut self) {
        let _ = self.node.kill();
        let _ = self.node.wait();
    }
}
