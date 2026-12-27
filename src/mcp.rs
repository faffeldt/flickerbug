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
    chip, export,
    formula::{COSTS, FUNCTIONS},
    sheet,
    store::{Error, Store},
};

const GUIDE: &str = include_str!("guide.md");
const DEFAULT_FRAMES: u32 = 12;
const MAX_FRAMES: u32 = 36;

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
    /// The complete animation file.
    toml: String,
    /// The revision from read_animation or your last write. Leave out only to create a new animation.
    revision: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
struct Render {
    name: String,
    /// Default 0.
    from_ms: Option<u32>,
    /// Exclusive, default is the end of the loop.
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
        description = "Read an animation file and its revision.",
        annotations(read_only_hint = true)
    )]
    fn read_animation(&self, Parameters(Name { name }): Parameters<Name>) -> Reply {
        let stored = self.store.read(&name).map_err(failure)?;
        Ok(CallToolResult::success(vec![
            ContentBlock::text(format!("revision: {}", stored.revision)),
            ContentBlock::text(stored.text),
        ]))
    }

    #[tool(
        description = "Create or replace an animation. Open editors show the change at once. \
            Invalid animations are not saved and the error says why."
    )]
    fn write_animation(
        &self,
        Parameters(Write {
            name,
            toml,
            revision,
        }): Parameters<Write>,
    ) -> Reply {
        let revision = self
            .store
            .write(&name, &toml, revision.as_deref())
            .map_err(failure)?;
        Ok(text(format!("saved, revision: {revision}")))
    }

    #[tool(
        description = "See an animation: one image with frames in reading order, each labelled with its time in ms. \
            Use it after every change. Narrow the range to check fast motion.",
        annotations(read_only_hint = true)
    )]
    fn render_animation(
        &self,
        Parameters(Render {
            name,
            from_ms,
            to_ms,
            frames,
        }): Parameters<Render>,
    ) -> Reply {
        let stored = self.store.read(&name).map_err(failure)?;
        let player = stored.player().map_err(failure)?;
        let from = from_ms.unwrap_or(0).min(player.duration_ms - 1);
        let to = to_ms
            .unwrap_or(player.duration_ms)
            .clamp(from + 1, player.duration_ms);
        let count = frames
            .unwrap_or(DEFAULT_FRAMES)
            .clamp(1, MAX_FRAMES)
            .min(to - from);
        let times: Vec<u32> = (0..count).map(|i| from + (to - from) * i / count).collect();
        let png = sheet::draw(&player, &times);
        Ok(CallToolResult::success(vec![
            ContentBlock::image(BASE64_STANDARD.encode(png), "image/png"),
            ContentBlock::text(format!(
                "revision {}, frames at {times:?} ms",
                stored.revision
            )),
        ]))
    }

    #[tool(
        description = "Measure how fast an animation runs on an ESP32-C3: whether it reaches its target_fps, \
            what limits it, how many LEDs would fit and which lines are expensive. Takes a few seconds.",
        annotations(read_only_hint = true)
    )]
    async fn measure_animation(&self, Parameters(Name { name }): Parameters<Name>) -> Reply {
        let stored = self.store.read(&name).map_err(failure)?;
        let animation = stored.animation().map_err(failure)?;
        let report = tokio::task::spawn_blocking(move || chip::measure(&name, &animation))
            .await
            .map_err(|error| failure(Error::Invalid(error.to_string())))?
            .map_err(Error::Invalid)
            .map_err(failure)?;
        Ok(text(format!("revision {}\n{report}", stored.revision)))
    }

    #[tool(
        description = "Get an animation as a standalone no_std Rust module.",
        annotations(read_only_hint = true)
    )]
    fn export_rust(&self, Parameters(Name { name }): Parameters<Name>) -> Reply {
        let animation = self
            .store
            .read(&name)
            .and_then(|stored| stored.animation())
            .map_err(failure)?;
        let source = export::to_rust(&name, &animation)
            .map_err(Error::Invalid)
            .map_err(failure)?;
        Ok(text(source))
    }
}

#[tool_handler]
impl ServerHandler for Mcp {
    fn get_info(&self) -> ServerConfig {
        let functions: Vec<String> = FUNCTIONS
            .iter()
            .map(|function| format!("- {} (~{} cycles)", function.help, function.cycles))
            .collect();
        let costs: Vec<String> = COSTS
            .iter()
            .map(|cost| format!("- {}: ~{} cycles", cost.title, cost.cycles))
            .collect();
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build()).with_instructions(
            format!(
                "{GUIDE}\n{}\n\nOther costs on the ESP32-C3:\n{}\n",
                functions.join("\n"),
                costs.join("\n")
            ),
        )
    }
}
