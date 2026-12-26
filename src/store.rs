//! Animations as TOML files in one directory, the single source of truth for the browser and agents.

use std::{
    fs,
    hash::{DefaultHasher, Hash, Hasher},
    io,
    path::PathBuf,
    sync::Mutex,
};

use crate::{animation::Animation, player::Player};

pub struct Store {
    dir: PathBuf,
    writing: Mutex<()>,
}

pub struct Stored {
    pub text: String,
    /// Changes whenever the file content changes.
    pub revision: String,
}

#[derive(Debug, PartialEq)]
pub enum Error {
    NotFound,
    Conflict,
    Invalid(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::NotFound => f.write_str("there is no animation with this name"),
            Error::Conflict => f.write_str(
                "the animation was changed since you read it, or already exists: read it again and redo your change",
            ),
            Error::Invalid(message) => f.write_str(message),
        }
    }
}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        match error.kind() {
            io::ErrorKind::NotFound => Error::NotFound,
            _ => Error::Invalid(error.to_string()),
        }
    }
}

impl Stored {
    pub fn animation(&self) -> Result<Animation, Error> {
        Ok(self.parse()?.0)
    }

    pub fn player(&self) -> Result<Player, Error> {
        Ok(self.parse()?.1)
    }

    pub fn parse(&self) -> Result<(Animation, Player), Error> {
        let animation = Animation::from_toml(&self.text).map_err(Error::Invalid)?;
        let player = Player::new(&animation).map_err(Error::Invalid)?;
        Ok((animation, player))
    }
}

impl Store {
    pub fn open(dir: impl Into<PathBuf>) -> io::Result<Self> {
        let dir = dir.into();
        fs::create_dir_all(&dir)?;
        Ok(Self {
            dir,
            writing: Mutex::new(()),
        })
    }

    pub fn list(&self) -> Result<Vec<String>, Error> {
        let mut names = Vec::new();
        for entry in fs::read_dir(&self.dir)? {
            let path = entry?.path();
            let name = path.file_stem().and_then(|name| name.to_str());
            if let Some(name) = name
                && path
                    .extension()
                    .is_some_and(|extension| extension == "toml")
                && is_name(name)
            {
                names.push(name.to_string());
            }
        }
        names.sort();
        Ok(names)
    }

    pub fn read(&self, name: &str) -> Result<Stored, Error> {
        let text = fs::read_to_string(self.path(name)?)?;
        Ok(Stored {
            revision: revision(&text),
            text,
        })
    }

    /// Saves a valid animation and returns its new revision.
    ///
    /// `based_on` is the revision the change started from, or `None` to create a new animation.
    pub fn write(&self, name: &str, text: &str, based_on: Option<&str>) -> Result<String, Error> {
        let path = self.path(name)?;
        let animation = Animation::from_toml(text).map_err(Error::Invalid)?;
        Player::new(&animation).map_err(Error::Invalid)?;

        let _writing = self.writing.lock().unwrap();
        let current = match self.read(name) {
            Ok(stored) => Some(stored.revision),
            Err(Error::NotFound) => None,
            Err(error) => return Err(error),
        };
        if current.as_deref() != based_on {
            return Err(Error::Conflict);
        }
        let unfinished = path.with_extension("toml.tmp");
        fs::write(&unfinished, text)?;
        fs::rename(unfinished, path)?;
        Ok(revision(text))
    }

    fn path(&self, name: &str) -> Result<PathBuf, Error> {
        if !is_name(name) {
            return Err(Error::Invalid(
                "names can only contain lowercase letters, digits, - and _".into(),
            ));
        }
        Ok(self.dir.join(format!("{name}.toml")))
    }
}

fn is_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

fn revision(text: &str) -> String {
    let mut hasher = DefaultHasher::new();
    text.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}
