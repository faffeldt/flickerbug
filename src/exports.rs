//! Encodes videos in the background, one after the other because ffmpeg already uses all cores.

use std::{
    fs::{self, File},
    io::{self, Read, Seek, SeekFrom},
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering::Relaxed},
        mpsc,
    },
    thread,
    time::Instant,
};

use serde::Serialize;
use tokio::sync::watch;

use crate::{
    player::Player,
    project::cache_dir,
    video::{self, Format, Progress},
};

pub struct Exports {
    all: Mutex<Vec<Arc<Export>>>,
    next_id: AtomicU64,
    queue: mpsc::Sender<Arc<Export>>,
}

pub struct Export {
    pub id: u64,
    pub name: String,
    pub format: Format,
    /// The animation as it was when the export was requested.
    player: Player,
    seconds: f32,
    progress: Progress,
    state: watch::Sender<State>,
}

#[derive(Clone)]
enum State {
    Queued,
    Running(Instant),
    Finished(Result<Arc<Video>, String>),
}

/// The file has no name anymore, so it disappears with the last user, even if flickerbug crashes.
pub struct Video {
    file: Mutex<File>,
    pub bytes: u64,
}

/// What the browser shows.
#[derive(Serialize)]
pub struct Overview {
    id: u64,
    name: String,
    format: Format,
    #[serde(flatten)]
    status: Status,
}

#[derive(Serialize)]
#[serde(tag = "status", rename_all = "lowercase")]
enum Status {
    Queued,
    Running {
        frames_done: u32,
        frames: u32,
        seconds: f32,
    },
    Done {
        bytes: u64,
    },
    Failed {
        reason: String,
    },
}

impl Default for Exports {
    fn default() -> Self {
        Self::new()
    }
}

impl Exports {
    pub fn new() -> Self {
        let (queue, waiting) = mpsc::channel::<Arc<Export>>();
        thread::spawn(move || {
            clean_up();
            for export in waiting {
                export.run();
            }
        });
        Self {
            all: Mutex::default(),
            next_id: AtomicU64::new(1),
            queue,
        }
    }

    pub fn start(&self, name: String, format: Format, player: Player, seconds: f32) -> Arc<Export> {
        let export = Arc::new(Export {
            id: self.next_id.fetch_add(1, Relaxed),
            name,
            format,
            player,
            seconds,
            progress: Progress::default(),
            state: watch::Sender::new(State::Queued),
        });
        self.all.lock().unwrap().push(export.clone());
        self.queue
            .send(export.clone())
            .expect("the worker runs as long as the queue exists");
        export
    }

    pub fn list(&self) -> Vec<Overview> {
        let all = self.all.lock().unwrap();
        all.iter().map(|export| export.overview()).collect()
    }

    pub fn find(&self, id: u64) -> Option<Arc<Export>> {
        let all = self.all.lock().unwrap();
        all.iter().find(|export| export.id == id).cloned()
    }

    /// Stops the export if it is not finished.
    pub fn remove(&self, id: u64) {
        self.all.lock().unwrap().retain(|export| {
            if export.id == id {
                export.progress.is_cancelled.store(true, Relaxed);
            }
            export.id != id
        });
    }
}

impl Export {
    /// Waits until the export is finished.
    pub async fn video(&self) -> Result<Arc<Video>, String> {
        let mut state = self.state.subscribe();
        let finished = state
            .wait_for(|state| matches!(state, State::Finished(_)))
            .await
            .map_err(|error| error.to_string())?;
        match &*finished {
            State::Finished(result) => result.clone(),
            _ => unreachable!("waited for the end"),
        }
    }

    fn run(&self) {
        let result = if self.progress.is_cancelled.load(Relaxed) {
            Err("cancelled".into())
        } else {
            self.state.send_replace(State::Running(Instant::now()));
            // A panic must not end the worker, because the other exports still need it.
            thread::scope(|scope| scope.spawn(|| self.encode()).join())
                .unwrap_or_else(|_| Err("the export crashed".into()))
        };
        self.state
            .send_replace(State::Finished(result.map(Arc::new)));
    }

    fn encode(&self) -> Result<Video, String> {
        let failed = |error: io::Error| format!("the video could not be saved: {error}");
        let dir = dir()?;
        fs::create_dir_all(&dir).map_err(failed)?;
        let (file, path) = tempfile::NamedTempFile::new_in(dir)
            .map_err(failed)?
            .into_parts();
        file.lock().map_err(failed)?;
        video::encode(
            &self.player,
            self.seconds,
            self.format,
            &path,
            &self.progress,
        )?;
        Ok(Video {
            bytes: file.metadata().map_err(failed)?.len(),
            file: Mutex::new(file),
        })
    }

    fn overview(&self) -> Overview {
        let status = match &*self.state.borrow() {
            State::Queued => Status::Queued,
            State::Running(since) => Status::Running {
                frames_done: self.progress.frames_done.load(Relaxed),
                frames: video::frames(self.seconds),
                seconds: since.elapsed().as_secs_f32(),
            },
            State::Finished(Ok(video)) => Status::Done { bytes: video.bytes },
            State::Finished(Err(reason)) => Status::Failed {
                reason: reason.clone(),
            },
        };
        Overview {
            id: self.id,
            name: self.name.clone(),
            format: self.format,
            status,
        }
    }
}

/// Lossless videos are too large for a /tmp in memory.
fn dir() -> Result<PathBuf, String> {
    Ok(cache_dir()?.join("flickerbug").join("exports"))
}

/// Deletes what a killed flickerbug left behind. The files of others that still run are locked.
fn clean_up() {
    let files = dir().ok().and_then(|dir| fs::read_dir(dir).ok());
    for file in files.into_iter().flatten().flatten() {
        if File::open(file.path()).is_ok_and(|open| open.try_lock().is_ok()) {
            let _ = fs::remove_file(file.path());
        }
    }
}

impl Video {
    /// Empty at the end. Several downloads can share the file.
    pub fn read(&self, at: u64, length: usize) -> io::Result<Vec<u8>> {
        let mut file = self.file.lock().unwrap();
        file.seek(SeekFrom::Start(at))?;
        let mut chunk = Vec::with_capacity(length);
        (&mut *file).take(length as u64).read_to_end(&mut chunk)?;
        Ok(chunk)
    }
}
