//! Encodes the whole loop as a GIF or video with ffmpeg.

use std::{
    io::{self, ErrorKind, Read, Write},
    path::Path,
    process::{Child, Command, ExitStatus, Stdio},
    sync::{
        atomic::{AtomicBool, AtomicU32, Ordering::Relaxed},
        mpsc,
    },
    thread,
    time::Duration,
};

use rgb::RGB8;
use serde::{Deserialize, Serialize};

use crate::{
    image::Image,
    player::{FRAME_MS, Player},
};

const MAX_PITCH: usize = 40;
const POLL: Duration = Duration::from_millis(20);

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    Gif,
    Webm,
    Mp4,
    /// Lossless.
    Mkv,
}

impl Format {
    pub fn extension(self) -> &'static str {
        match self {
            Format::Gif => "gif",
            Format::Webm => "webm",
            Format::Mp4 => "mp4",
            Format::Mkv => "mkv",
        }
    }

    pub fn content_type(self) -> &'static str {
        match self {
            Format::Gif => "image/gif",
            Format::Webm => "video/webm",
            Format::Mp4 => "video/mp4",
            Format::Mkv => "video/x-matroska",
        }
    }

    fn muxer(self) -> &'static str {
        match self {
            Format::Mkv => "matroska",
            _ => self.extension(),
        }
    }

    /// The longer side in pixels, unless the panel itself has more LEDs than that.
    fn size(self) -> usize {
        match self {
            Format::Gif => 640,
            Format::Webm | Format::Mp4 | Format::Mkv => 1280,
        }
    }

    fn encoder(self) -> &'static [&'static str] {
        match self {
            // One palette per frame keeps ffmpeg from holding the whole loop in memory.
            Format::Gif => &[
                "-filter_complex",
                "split[a][b];[a]palettegen=stats_mode=single[p];[b][p]paletteuse=new=1:dither=none",
            ],
            Format::Webm => &[
                "-c:v",
                "libvpx-vp9",
                "-crf",
                "24",
                "-b:v",
                "0",
                "-deadline",
                "realtime",
                "-cpu-used",
                "7",
                "-row-mt",
                "1",
                "-pix_fmt",
                "yuv420p",
            ],
            Format::Mp4 => &[
                "-c:v",
                "libx264",
                "-crf",
                "16",
                "-preset",
                "veryfast",
                "-pix_fmt",
                "yuv420p",
                "-movflags",
                "+faststart",
            ],
            // Keeps all of RGB, which H.264 in MP4 only does in a variant that few programs play.
            Format::Mkv => &[
                "-c:v", "ffv1", "-level", "3", "-slices", "16", "-pix_fmt", "bgr0",
            ],
        }
    }
}

/// Shared between the encoder and whoever watches or stops it.
#[derive(Default)]
pub struct Progress {
    pub frames_done: AtomicU32,
    pub is_cancelled: AtomicBool,
}

pub fn frames(player: &Player) -> u32 {
    player.duration_ms.div_ceil(FRAME_MS)
}

/// Not into a pipe, because some formats need to seek.
pub fn encode(
    player: &Player,
    format: Format,
    path: &Path,
    progress: &Progress,
) -> Result<(), String> {
    let layout = &player.layout;
    let pitch = (format.size() / layout.width.max(layout.height)).clamp(1, MAX_PITCH);
    // The video codecs only take even sizes.
    let [width, height] =
        [layout.width, layout.height].map(|side| (side * pitch).next_multiple_of(2));

    let mut ffmpeg = Command::new("ffmpeg")
        .args([
            "-loglevel",
            "error",
            "-y",
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgb24",
        ])
        .args(["-s", &format!("{width}x{height}")])
        .args(["-r", &(1000 / FRAME_MS).to_string(), "-i", "-"])
        .args(format.encoder())
        .args(["-f", format.muxer()])
        .arg(path)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| match error.kind() {
            ErrorKind::NotFound => "install ffmpeg to export videos".to_string(),
            _ => format!("ffmpeg did not start: {error}"),
        })?;
    let input = ffmpeg.stdin.take().expect("stdin is piped");
    let mut errors = ffmpeg.stderr.take().expect("stderr is piped");

    let draw = |frame| {
        let mut image = Image::new(width, height, RGB8::default());
        let leds = player.frame(frame * FRAME_MS);
        image.leds(0, 0, pitch as f32, layout, &leds);
        image.pixels
    };
    thread::scope(|scope| {
        let reason = scope.spawn(move || {
            let mut reason = Vec::new();
            let _ = errors.read_to_end(&mut reason);
            String::from_utf8_lossy(&reason).trim().to_string()
        });
        let sent = send_frames(input, frames(player), draw, progress);
        let status = wait(&mut ffmpeg, progress).map_err(|error| error.to_string())?;
        if progress.is_cancelled.load(Relaxed) {
            return Err("cancelled".into());
        }
        if !status.success() {
            let reason = reason.join().unwrap_or_default();
            return Err(format!("ffmpeg failed: {reason}"));
        }
        sent.map_err(|error| error.to_string())
    })
}

/// Draws on all cores while ffmpeg encodes. Every thread is at most two frames ahead, which limits the memory.
fn send_frames(
    mut input: impl Write,
    frames: u32,
    draw: impl Fn(u32) -> Vec<u8> + Sync,
    progress: &Progress,
) -> io::Result<()> {
    let threads = thread::available_parallelism().map_or(1, usize::from);
    let draw = &draw;
    thread::scope(|scope| {
        let drawn: Vec<_> = (0..threads)
            .map(|first| {
                let (sender, receiver) = mpsc::sync_channel(1);
                scope.spawn(move || {
                    (0..frames)
                        .skip(first)
                        .step_by(threads)
                        .try_for_each(|frame| sender.send(draw(frame)))
                });
                receiver
            })
            .collect();
        for (frame, drawn) in (0..frames).zip(drawn.iter().cycle()) {
            if progress.is_cancelled.load(Relaxed) {
                break;
            }
            let image = drawn.recv().expect("drawing a valid animation cannot fail");
            input.write_all(&image)?;
            progress.frames_done.store(frame + 1, Relaxed);
        }
        Ok(())
    })
}

fn wait(ffmpeg: &mut Child, progress: &Progress) -> io::Result<ExitStatus> {
    loop {
        if progress.is_cancelled.load(Relaxed) {
            ffmpeg.kill()?;
        }
        if let Some(status) = ffmpeg.try_wait()? {
            return Ok(status);
        }
        thread::sleep(POLL);
    }
}
