use eframe::egui;
use std::cell::RefCell;
use tree_sitter_highlight::{Highlight, HighlightConfiguration, HighlightEvent, Highlighter};

const TS_LIMIT_BYTES: usize = 100_000;

const NAMES: &[&str] = &[
    "attribute",
    "comment",
    "constant",
    "constant.builtin",
    "constructor",
    "embedded",
    "function",
    "function.builtin",
    "keyword",
    "module",
    "number",
    "operator",
    "property",
    "property.builtin",
    "punctuation",
    "punctuation.bracket",
    "punctuation.delimiter",
    "punctuation.special",
    "string",
    "string.special",
    "tag",
    "type",
    "type.builtin",
    "variable",
    "variable.builtin",
    "variable.parameter",
];

fn color_for(name: &str) -> (egui::Color32, bool) {
    match name {
        "keyword" => (crate::theme::blue(), false),
        "string" | "string.special" => (crate::theme::accent(), false),
        "comment" => (crate::theme::faint(), true),
        "number" | "constant" | "constant.builtin" => (crate::theme::warning(), false),
        "function" | "function.builtin" | "constructor" => (crate::theme::warning(), false),
        "type" | "type.builtin" | "module" | "tag" => (crate::theme::lavender(), false),
        "attribute" => (crate::theme::lavender(), false),
        "operator" => (crate::theme::blue(), false),
        _ => (crate::theme::text(), false),
    }
}

fn make_config(
    name: &str,
    lang: tree_sitter_language::LanguageFn,
    highlights: &str,
    injections: &str,
) -> Option<HighlightConfiguration> {
    let mut config =
        HighlightConfiguration::new(lang.into(), name, highlights, injections, "").ok()?;
    config.configure(NAMES);
    Some(config)
}

struct Configs {
    rust: Option<HighlightConfiguration>,
    json: Option<HighlightConfiguration>,
    js: Option<HighlightConfiguration>,
    toml: Option<HighlightConfiguration>,
}

impl Configs {
    fn new() -> Self {
        Self {
            rust: make_config(
                "rust",
                tree_sitter_rust::LANGUAGE,
                tree_sitter_rust::HIGHLIGHTS_QUERY,
                tree_sitter_rust::INJECTIONS_QUERY,
            ),
            json: make_config(
                "json",
                tree_sitter_json::LANGUAGE,
                tree_sitter_json::HIGHLIGHTS_QUERY,
                "",
            ),
            js: make_config(
                "javascript",
                tree_sitter_javascript::LANGUAGE,
                tree_sitter_javascript::HIGHLIGHT_QUERY,
                tree_sitter_javascript::INJECTIONS_QUERY,
            ),
            toml: make_config(
                "toml",
                tree_sitter_toml_ng::LANGUAGE,
                tree_sitter_toml_ng::HIGHLIGHTS_QUERY,
                "",
            ),
        }
    }

    fn for_lang(&self, lang: &str) -> Option<&HighlightConfiguration> {
        match lang {
            "rust" => self.rust.as_ref(),
            "json" => self.json.as_ref(),
            "js" | "ts" => self.js.as_ref(),
            "toml" => self.toml.as_ref(),
            _ => None,
        }
    }
}

thread_local! {
    static HIGHLIGHTER: RefCell<Highlighter> = RefCell::new(Highlighter::new());
    static CONFIGS: Configs = Configs::new();
}

/// Tree-sitter highlight to LayoutJob. Returns None if unsupported/over limit/failed
/// so the caller can fall back to the keyword highlighter.
///
/// `font_size` is threaded in rather than fixed here: the editor's face is a
/// setting, and a highlighted buffer whose spans were laid out at a different
/// size from the plain-text fallback would change size as you typed.
pub fn ts_job(text: &str, lang: &str, font_size: f32) -> Option<egui::text::LayoutJob> {
    use egui::text::{LayoutJob, TextFormat};
    if text.len() > TS_LIMIT_BYTES || !text.is_char_boundary(text.len()) {
        return None;
    }
    CONFIGS.with(|configs| {
        let config = configs.for_lang(lang)?;
        HIGHLIGHTER.with(|cell| {
            let mut highlighter = cell.borrow_mut();
            let highlights = highlighter
                .highlight(config, text.as_bytes(), None, None, |_| None)
                .ok()?;
            let mono = egui::FontId::monospace(font_size);
            let mut job = LayoutJob::default();
            let mut stack: Vec<(egui::Color32, bool)> = Vec::new();
            let normal = (crate::theme::text(), false);
            for event in highlights {
                match event.ok()? {
                    HighlightEvent::Source { start, end } => {
                        let (color, italics) = stack.last().copied().unwrap_or(normal);
                        // Tree-sitter gives byte offsets; guard against any
                        // non-boundary slice so a weird file can't crash us.
                        let slice = text.get(start..end).unwrap_or("");
                        job.append(
                            slice,
                            0.0,
                            TextFormat {
                                color,
                                font_id: mono.clone(),
                                italics,
                                ..Default::default()
                            },
                        );
                    }
                    HighlightEvent::HighlightStart(Highlight(idx)) => {
                        let name = NAMES.get(idx).copied().unwrap_or("");
                        stack.push(color_for(name));
                    }
                    HighlightEvent::HighlightEnd => {
                        stack.pop();
                    }
                }
            }
            Some(job)
        })
    })
}
