//! The tools agents use to read, change and look at animations.

use std::sync::Arc;

use base64::{Engine, prelude::BASE64_STANDARD};
use rmcp::{
    ServerHandler,
    handler::server::wrapper::Parameters,
    model::{CallToolResult, ContentBlock, ServerCapabilities, ServerConfig},
    schemars::{self, JsonSchema},
    tool, tool_handler, tool_router,
};
use serde::Deserialize;

use crate::{
    chip,
    player::Player,
    project, reference, sheet,
    store::{Error, Store},
};

const GUIDE: &str = include_str!("guide.md");
const DEFAULT_FRAMES: u32 = 12;
const MAX_FRAMES: u32 = 36;
const DEFAULT_MS: u32 = 5000;

#[derive(Clone)]
pub struct Mcp {
    store: Arc<Store>,
}

#[derive(Deserialize, JsonSchema)]
struct Name {
    name: String,
}

#[derive(Deserialize, JsonSchema)]
struct Write {
    name: String,
    /// The complete program.
    code: String,
    /// The revision from read_animation or your last write. Leave out only to create a new animation.
    revision: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
struct Render {
    name: String,
    /// Default 0.
    from_ms: Option<u32>,
    /// Exclusive, default is 5 seconds after from_ms.
    to_ms: Option<u32>,
    /// Evenly spaced frames in the range, 1 to 36, default 12. Fewer frames are drawn larger.
    frames: Option<u32>,
}

type Reply = Result<CallToolResult, CallToolResult>;

fn text(text: impl Into<String>) -> CallToolResult {
    CallToolResult::success(vec![ContentBlock::text(text)])
}

fn failure(error: Error) -> CallToolResult {
    CallToolResult::error(vec![ContentBlock::text(error.to_string())])
}

#[tool_router]
impl Mcp {
    pub fn new(store: Arc<Store>) -> Self {
        Self { store }
    }

    #[tool(
        description = "List the names of all animations.",
        annotations(read_only_hint = true)
    )]
    fn list_animations(&self) -> Reply {
        let names = self.store.list().map_err(failure)?;
        Ok(text(names.join("\n")))
    }

    #[tool(
        description = "Read the code of an animation and its revision.",
        annotations(read_only_hint = true)
    )]
    fn read_animation(&self, Parameters(Name { name }): Parameters<Name>) -> Reply {
        let stored = self.store.read(&name).map_err(failure)?;
        Ok(CallToolResult::success(vec![
            ContentBlock::text(format!("revision: {}", stored.revision)),
            ContentBlock::text(stored.code),
        ]))
    }

    #[tool(
        description = "Create or replace an animation. Open editors show the change at once. \
            Answers with what the compiler says. Code with errors is saved, but editors keep showing what worked last."
    )]
    async fn write_animation(
        &self,
        Parameters(Write {
            name,
            code,
            revision,
        }): Parameters<Write>,
    ) -> Reply {
        let revision = self
            .store
            .write(&name, &code, revision.as_deref())
            .map_err(failure)?;
        let build = blocking(move || project::build(&code)).await?;
        let reply = format!("saved, revision: {revision}\n{}", build.report());
        if build.program.is_none() {
            return Err(CallToolResult::error(vec![ContentBlock::text(reply)]));
        }
        Ok(text(reply.trim_end()))
    }

    #[tool(
        description = "See an animation: one image with frames in reading order, each labelled with its time in ms. \
            Use it after every change. Narrow the range to check fast motion.",
        annotations(read_only_hint = true)
    )]
    async fn render_animation(
        &self,
        Parameters(Render {
            name,
            from_ms,
            to_ms,
            frames,
        }): Parameters<Render>,
    ) -> Reply {
        let stored = self.store.read(&name).map_err(failure)?;
        let from = from_ms.unwrap_or(0).min(u32::MAX - DEFAULT_MS);
        let to = to_ms.unwrap_or(from + DEFAULT_MS).max(from + 1);
        let count = frames
            .unwrap_or(DEFAULT_FRAMES)
            .clamp(1, MAX_FRAMES)
            .min(to - from);
        let sheet =
            blocking(move || sheet::draw(&Player::new(&stored.code)?, from, to, count)).await?;
        let mut description = format!(
            "revision {}, frames at {:?} ms",
            stored.revision, sheet.times
        );
        if sheet.is_fresh {
            description += "\nRunning up to some of these frames would take too long, so the program was started again \
                shortly before them. If it remembers things between frames, it looks different in reality.";
        }
        if !sheet.printed.is_empty() {
            description += &format!("\nPrinted, the last lines:\n{}", sheet.printed);
        }
        Ok(CallToolResult::success(vec![
            ContentBlock::image(BASE64_STANDARD.encode(sheet.png), "image/png"),
            ContentBlock::text(description),
        ]))
    }

    #[tool(
        description = "Measure how fast an animation runs on an ESP32-C3: whether it reaches its target_fps, \
            what limits it, how many LEDs would fit and which lines are expensive. Takes a few seconds.",
        annotations(read_only_hint = true)
    )]
    async fn measure_animation(&self, Parameters(Name { name }): Parameters<Name>) -> Reply {
        let stored = self.store.read(&name).map_err(failure)?;
        let report = blocking(move || chip::measure(&stored.code)).await?;
        Ok(text(format!("revision {}\n{report}", stored.revision)))
    }
}

/// For work that takes long or waits for other programs.
async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, CallToolResult> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|error| failure(Error::Invalid(error.to_string())))?
        .map_err(|error| failure(Error::Invalid(error)))
}

#[tool_handler]
impl ServerHandler for Mcp {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_instructions(format!("{GUIDE}{}", reference::to_markdown()))
    }
}
