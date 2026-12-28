//! Lists what an animation can use, straight from the code that does it.

use std::sync::LazyLock;

use serde::Serialize;
use syn::{Attribute, Expr, ImplItem, Item, Lit, Meta, Visibility, spanned::Spanned};

const SOURCES: [&str; 3] = [
    include_str!("../project/flickerbug/src/leds.rs"),
    include_str!("../project/flickerbug/src/lib.rs"),
    include_str!("../project/flickerbug/src/font.rs"),
];

#[derive(Debug, Serialize)]
pub struct Entry {
    pub group: Group,
    pub name: String,
    /// As in the code, without a body.
    pub signature: String,
    /// Markdown.
    pub help: String,
    /// What a call takes on the ESP32-C3, if somebody measured it.
    pub cycles: Option<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub enum Group {
    Start,
    Leds,
    Functions,
    Colors,
    Types,
}

/// Something other than a function that takes time on the ESP32-C3.
pub const COSTS: &[(&str, u32)] = &[
    ("each LED, whatever the code does", 1000),
    ("+ - *", 80),
    ("/", 130),
    ("%", 160),
];

pub static ENTRIES: LazyLock<Vec<Entry>> = LazyLock::new(|| {
    let mut entries = Vec::new();
    for source in SOURCES {
        let file = syn::parse_file(source).expect("the compiler accepts it, too");
        file.items.iter().for_each(|item| add(item, &mut entries));
    }
    entries.sort_by_key(|entry| entry.group as usize);
    entries
});

fn add(item: &Item, entries: &mut Vec<Entry>) {
    let is_public = |visibility: &Visibility| matches!(visibility, Visibility::Public(_));
    let text = |item: &dyn Fn() -> Option<String>| item().unwrap_or_default();
    match item {
        Item::Macro(item) => {
            if let Some(name) = &item.ident {
                entries.extend(entry(
                    Group::Start,
                    format!("{name}!"),
                    String::new(),
                    &item.attrs,
                ));
            }
        }
        Item::Fn(item) if is_public(&item.vis) => {
            let signature = text(&|| item.sig.span().source_text());
            let name = item.sig.ident.to_string();
            entries.extend(entry(Group::Functions, name, signature, &item.attrs));
        }
        Item::Const(item) if is_public(&item.vis) => {
            let name = item.ident.to_string();
            let value = text(&|| item.expr.span().source_text());
            let is_color = item.ty.span().source_text().as_deref() == Some("Color");
            let (group, signature) = if is_color {
                (Group::Colors, value)
            } else {
                (Group::Types, String::new())
            };
            entries.extend(entry(group, name, signature, &item.attrs));
        }
        Item::Struct(item) if is_public(&item.vis) => {
            entries.extend(entry(
                Group::Types,
                item.ident.to_string(),
                String::new(),
                &item.attrs,
            ));
        }
        Item::Enum(item) if is_public(&item.vis) => {
            let variants: Vec<_> = item
                .variants
                .iter()
                .map(|it| it.ident.to_string())
                .collect();
            let signature = variants.join(", ");
            entries.extend(entry(
                Group::Types,
                item.ident.to_string(),
                signature,
                &item.attrs,
            ));
        }
        Item::Impl(item) if item.trait_.is_none() => {
            if item.self_ty.span().source_text().as_deref() != Some("Leds") {
                return;
            }
            for item in &item.items {
                if let ImplItem::Fn(item) = item
                    && is_public(&item.vis)
                {
                    let signature = text(&|| item.sig.span().source_text());
                    let name = format!("leds.{}", item.sig.ident);
                    entries.extend(entry(Group::Leds, name, signature, &item.attrs));
                }
            }
        }
        _ => {}
    }
}

/// Nothing for what is hidden.
fn entry(group: Group, name: String, signature: String, attributes: &[Attribute]) -> Option<Entry> {
    let mut help = String::new();
    for attribute in attributes.iter().filter(|it| it.path().is_ident("doc")) {
        let Meta::NameValue(doc) = &attribute.meta else {
            return None;
        };
        if let Expr::Lit(text) = &doc.value
            && let Lit::Str(text) = &text.lit
        {
            let text = text.value();
            help += text.strip_prefix(' ').unwrap_or(&text);
            help += "\n";
        }
    }
    let cycles = help
        .split_once("Takes about ")
        .and_then(|(_, rest)| rest.split(' ').next()?.parse().ok());
    Some(Entry {
        group,
        name,
        signature,
        help: without_links(help.trim()),
        cycles,
    })
}

/// Only rustdoc knows where the links lead.
fn without_links(help: &str) -> String {
    let mut text = String::new();
    let mut rest = help;
    while let Some((before, link)) = rest.split_once("[`") {
        let Some((title, after)) = link.split_once("`]") else {
            break;
        };
        text += &format!("{before}`{title}`");
        rest = after;
        if let Some((_, after)) = after.strip_prefix('(').and_then(|it| it.split_once(')')) {
            rest = after;
        }
    }
    text + rest
}

/// For agents.
pub fn to_markdown() -> String {
    let mut text = String::new();
    let mut group = None;
    for entry in &*ENTRIES {
        if group != Some(entry.group) {
            group = Some(entry.group);
            text += &format!("\n{:?}:\n", entry.group);
        }
        let title = match entry.signature.as_str() {
            "" => entry.name.clone(),
            signature if entry.group == Group::Leds || entry.group == Group::Functions => {
                signature.trim_start_matches("const ").to_string()
            }
            signature => format!("{}: {signature}", entry.name),
        };
        let help = entry.help.replace('\n', "\n  ");
        text += format!("- `{title}` {help}").trim_end();
        text += "\n";
    }
    text += "\nOther costs on the ESP32-C3:\n";
    for (title, cycles) in COSTS {
        text += &format!("- {title}: ~{cycles} cycles\n");
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_that_can_be_called_is_explained() {
        for entry in &*ENTRIES {
            assert!(
                entry.group == Group::Colors || !entry.help.is_empty(),
                "{}",
                entry.name
            );
        }
        let find = |name: &str| ENTRIES.iter().find(|entry| entry.name == name).unwrap();
        assert_eq!(find("sin").signature, "fn sin(angle: f32) -> f32");
        assert_eq!(find("sin").cycles, Some(1600));
        assert!(find("leds.text").signature.contains("font: &Font"));
        assert!(find("panel!").help.contains("panel!(width, height)"));
        assert!(!ENTRIES.iter().any(|entry| entry.name == "panel_leds"));
    }
}
