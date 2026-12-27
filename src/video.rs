//! Encodes the whole loop as a GIF or video with ffmpeg.

use std::{
    io::{ErrorKind, Write},
    process::{Command, Stdio},
    thread,
};

use rgb::RGB8;
use serde::Deserialize;

use crate::{
    image::Image,
    player::{FRAME_MS, Player},
};

const MAX_PITCH: usize = 40;

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    Gif,
    Webm,
    Mp4,
}

impl Format {
    pub fn extension(self) -> &'static str {
        match self {
            Format::Gif => "gif",
            Format::Webm => "webm",
            Format::Mp4 => "mp4",
        }
    }

    pub fn content_type(self) -> &'static str {
        match self {
            Format::Gif => "image/gif",
            Format::Webm => "video/webm",
            Format::Mp4 => "video/mp4",
        }
    }

    /// The longer side in pixels, unless the panel itself has more LEDs than that.
    fn size(self) -> usize {
        match self {
            Format::Gif => 640,
            Format::Webm | Format::Mp4 => 1280,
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
        }
    }
}

pub fn encode(player: &Player, format: Format) -> Result<Vec<u8>, String> {
    let layout = &player.layout;
    let pitch = (format.size() / layout.width.max(layout.height)).clamp(1, MAX_PITCH);
    // The video codecs only take even sizes.
    let [width, height] =
        [layout.width, layout.height].map(|side| (side * pitch).next_multiple_of(2));

    // Not a pipe, because MP4 needs to seek.
    let file = tempfile::NamedTempFile::new().map_err(|error| error.to_string())?;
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
        .args(["-f", format.extension()])
        .arg(file.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| match error.kind() {
            ErrorKind::NotFound => "install ffmpeg to export videos".to_string(),
            _ => format!("ffmpeg did not start: {error}"),
        })?;

    let draw = |t_ms| {
        let mut image = Image::new(width, height, RGB8::default());
        image.leds(0, 0, pitch as f32, layout, &player.frame(t_ms));
        image.pixels
    };
    let mut input = ffmpeg.stdin.take().expect("stdin is piped");
    let times: Vec<u32> = (0..player.duration_ms).step_by(FRAME_MS as usize).collect();
    let threads = thread::available_parallelism().map_or(1, usize::from);
    let sent = times.chunks(threads).try_for_each(|times| {
        thread::scope(|scope| {
            let frames: Vec<_> = times
                .iter()
                .map(|&t_ms| scope.spawn(move || draw(t_ms)))
                .collect();
            frames.into_iter().try_for_each(|frame| {
                input.write_all(&frame.join().expect("drawing a valid animation cannot fail"))
            })
        })
    });
    drop(input);

    let result = ffmpeg
        .wait_with_output()
        .map_err(|error| error.to_string())?;
    if !result.status.success() {
        let reason = String::from_utf8_lossy(&result.stderr);
        return Err(format!("ffmpeg failed: {}", reason.trim()));
    }
    sent.map_err(|error| error.to_string())?;
    std::fs::read(file.path()).map_err(|error| error.to_string())
}
