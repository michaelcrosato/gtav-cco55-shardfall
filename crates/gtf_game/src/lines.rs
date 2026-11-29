//! The game's lines (AI Hub Languages v1, `pav_core::lines`): every word a player reads, by id,
//! in the player's language.
//!
//! - **The book** (`book`): `content/freeway/lines.toml` (the language, the names to keep, the
//!   translators' brief) and the files under `content/freeway/lines/` (menus, HUD, prompts,
//!   phone, help: written by hand), then lines made from the game data (missions, activities,
//!   vehicles, weapons, shops, the crew, the radio), so a line written in a data file is
//!   translatable under a stable id without being written twice. `gtf lines out=FILE` writes it
//!   as the page's `game-lines` block.
//! - **In code**: [`tr!`](crate::tr) gives a hand-written line; [`data`] a line made from data
//!   (its id and the data's own English, shown when the book has no such id: a file edited
//!   while the game runs); [`Text`] keeps a line in the game's state (a note, a text message)
//!   as its id, its English and its blanks, made into words only when shown.
//! - **Reading order**: lines come back in reading order (`lines::logical`). The UI kit lays
//!   them out, right to left included, and keeps the markup (`~y~`, `~btn:r2~`) as markup.
//!
//! The simulation never reads a line: a test or a rule compares ids or the English (`Text::en`).

use pav_core::lines::{Arg, Book, Line, logical, or_original_logical};
use serde::{Deserialize, Serialize};

/// A line from the book in the player's language, in reading order, its `{blanks}` filled:
/// `tr!("hud.wasted")`, `tr!("hud.cash", amount = n)`.
#[macro_export]
macro_rules! tr {
    ($id:expr) => {
        pav_core::lines::logical($id, &[])
    };
    ($id:expr, $($name:ident = $val:expr),+ $(,)?) => {
        pav_core::lines::logical($id, &[$((stringify!($name), pav_core::lines::Arg::from($val))),+])
    };
}

/// The hand-written line files under `content/freeway/lines/` (each one area of the game).
pub const FILES: &[(&str, &str)] = &[
    ("frontend", include_str!("../../../content/freeway/lines/frontend.toml")),
    ("hud", include_str!("../../../content/freeway/lines/hud.toml")),
    ("world", include_str!("../../../content/freeway/lines/world.toml")),
    ("activities", include_str!("../../../content/freeway/lines/activities.toml")),
    ("missions", include_str!("../../../content/freeway/lines/missions.toml")),
    ("session", include_str!("../../../content/freeway/lines/session.toml")),
];

/// A line made from data: its translation when the book has `id`, else `en` (the data's own
/// words: a file changed while the game runs), through the test languages either way.
pub fn data(id: &str, en: &str) -> String {
    or_original_logical(id, en)
}

/// A line kept in the game's state until it is shown: a note, a text message, a help line.
/// `en` is the English as the book has it (what tests and saves read); `args` fill its blanks.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Text {
    /// The line's id in the book ("" for words that have none: a player's name).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    pub en: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub args: Vec<(String, TextArg)>,
}

/// A blank's value in a [`Text`]: a number, words shown as they are, or another line (a place,
/// a name the book has), shown in the player's language too.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum TextArg {
    Int(i64),
    Num(f64),
    Text(String),
    Line(Box<Text>),
}

impl Text {
    /// A hand-written line (`tr!`'s id), its English filled in now for tests and saves.
    pub fn line(id: &str, args: &[(&str, TextArg)]) -> Self {
        let en = english(id, args);
        Self { id: id.into(), en, args: args.iter().map(|(k, v)| (k.to_string(), v.clone())).collect() }
    }

    /// A line made from data: its id and the data's English.
    pub fn data(id: impl Into<String>, en: impl Into<String>) -> Self {
        Self { id: id.into(), en: en.into(), args: Vec::new() }
    }

    /// Words that are not a line (a name, a number): shown as they are.
    pub fn raw(en: impl Into<String>) -> Self {
        Self { id: String::new(), en: en.into(), args: Vec::new() }
    }

    /// The words to show, in the player's language and reading order.
    pub fn show(&self) -> String {
        if self.id.is_empty() {
            return self.en.clone();
        }
        if self.args.is_empty() {
            return data(&self.id, &self.en);
        }
        let args: Vec<(&str, Arg)> = self.args.iter().map(|(k, v)| (k.as_str(), v.to_arg())).collect();
        // (A blank that is a line is made into words first, in the same language.)
        if pav_core::lines::book().lines.contains_key(&self.id) { logical(&self.id, &args) } else { self.en.clone() }
    }
}

impl From<String> for Text {
    fn from(en: String) -> Self {
        Text::raw(en)
    }
}

impl From<&str> for Text {
    fn from(en: &str) -> Self {
        Text::raw(en)
    }
}

impl TextArg {
    fn to_arg(&self) -> Arg {
        match self {
            TextArg::Int(i) => Arg::Int(*i),
            TextArg::Num(n) => Arg::Num(*n),
            TextArg::Text(t) => Arg::Text(t.clone()),
            TextArg::Line(t) => Arg::Text(t.show()),
        }
    }
}

impl From<Text> for TextArg {
    fn from(v: Text) -> Self {
        TextArg::Line(Box::new(v))
    }
}

impl From<i64> for TextArg {
    fn from(v: i64) -> Self {
        TextArg::Int(v)
    }
}

impl From<i32> for TextArg {
    fn from(v: i32) -> Self {
        TextArg::Int(v as i64)
    }
}

impl From<u32> for TextArg {
    fn from(v: u32) -> Self {
        TextArg::Int(v as i64)
    }
}

impl From<usize> for TextArg {
    fn from(v: usize) -> Self {
        TextArg::Int(v as i64)
    }
}

impl From<f32> for TextArg {
    fn from(v: f32) -> Self {
        TextArg::Num(v as f64)
    }
}

impl From<String> for TextArg {
    fn from(v: String) -> Self {
        TextArg::Text(v)
    }
}

impl From<&str> for TextArg {
    fn from(v: &str) -> Self {
        TextArg::Text(v.to_string())
    }
}

/// A line's English with its blanks filled, as the book has it (for `Text::en`: what tests and
/// saves read, whatever language is in use).
pub fn english(id: &str, args: &[(&str, TextArg)]) -> String {
    let book = pav_core::lines::book();
    let Some(line) = book.lines.get(id) else { return id.to_string() };
    let text = match line {
        Line::Text(t) => t.clone(),
        Line::Plural(forms) => {
            let n = args.iter().find(|(k, _)| *k == "count").map_or(0.0, |(_, v)| match v {
                TextArg::Int(i) => *i as f64,
                TextArg::Num(n) => *n,
                TextArg::Text(t) => t.parse().unwrap_or(0.0),
                TextArg::Line(t) => t.en.parse().unwrap_or(0.0),
            });
            let form = pav_core::lines::plural_category("en", n);
            forms.get(form).or_else(|| forms.get("other")).cloned().unwrap_or_default()
        }
    };
    let mut out = text;
    for (k, v) in args {
        let s = match v {
            TextArg::Int(i) => pav_core::lines::format_int("en", *i),
            TextArg::Num(n) => pav_core::lines::format_number("en", *n),
            TextArg::Text(t) => t.clone(),
            TextArg::Line(t) => t.en.clone(),
        };
        out = out.replace(&format!("{{{k}}}"), &s);
    }
    out
}

/// The id piece for a data key: lowercase letters, digits and `_`.
pub fn key_id(key: &str) -> String {
    pav_core::arpg::lines::key_id(key)
}

/// The book: the hand-written files, then the lines made from data.
pub fn book() -> Book {
    let main = crate::content::text("lines.toml", include_str!("../../../content/freeway/lines.toml"));
    let mut b: Book = toml::from_str(&main).unwrap_or_else(|e| {
        log::error!("content/freeway/lines.toml: {e}");
        Book { language: "en".into(), ..Default::default() }
    });
    b.version = 1;
    for (name, built_in) in FILES {
        let text = crate::content::text(&format!("lines/{name}.toml"), built_in);
        match toml::from_str::<Part>(&text) {
            Ok(part) => {
                for (id, line) in part.lines {
                    b.lines.entry(id).or_insert(line);
                }
                b.notes.extend(part.notes);
                b.max.extend(part.max);
            }
            Err(e) => log::error!("content/freeway/lines/{name}.toml: {e}"),
        }
    }
    data_lines(&mut b);
    b
}

/// One hand-written file under `content/freeway/lines/`.
#[derive(Deserialize, Default)]
#[serde(default)]
struct Part {
    lines: std::collections::BTreeMap<String, Line>,
    notes: std::collections::BTreeMap<String, String>,
    max: std::collections::BTreeMap<String, u32>,
}

/// Lines made from the game data (ids in `docs/gtf/LANGUAGES.md`).
fn data_lines(b: &mut Book) {
    // The UI kit's own words (the map's legend, toggles, the loading card).
    pav_core::present::kit_lines(b);
    crate::missions::add_lines(b);
    crate::activities::add_lines(b);
    crate::attract::add_lines(b);
    crate::cards::add_lines(b);
    crate::combat::add_lines(b);
    crate::enemies::add_lines(b);
    crate::protagonists::add_lines(b);
    crate::radio::add_lines(b);
    crate::shops::add_lines(b);
    crate::vehicles::add_lines(b);
}

/// Makes the game's book the one `pav_core::lines` serves (`register`).
pub fn install() {
    pav_core::lines::set_source(book);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_book_is_valid() {
        let b = book();
        assert_eq!(b.language, "en");
        for (id, line) in &b.lines {
            assert!(pav_core::lines::valid_id(id), "bad id {id}");
            let ok = match line {
                Line::Text(t) => !t.trim().is_empty(),
                Line::Plural(f) => f.contains_key("other") && f.values().all(|t| !t.trim().is_empty()),
            };
            assert!(ok, "{id}: an empty line, or plural forms without `other`");
        }
        for id in b.notes.keys().chain(b.max.keys()) {
            assert!(b.lines.contains_key(id), "a note or max for {id}, which has no line");
        }
    }

    /// Every id the code names (`tr!("...")`, `Text::line("...")`) is in the book.
    #[test]
    fn every_line_the_code_names_is_in_the_book() {
        let b = book();
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut missing = Vec::new();
        let mut files = vec![src.clone()];
        while let Some(p) = files.pop() {
            if p.is_dir() {
                files.extend(std::fs::read_dir(&p).unwrap().map(|e| e.unwrap().path()));
                continue;
            }
            // (This file names the patterns themselves.)
            if p.extension().is_none_or(|e| e != "rs") || p.ends_with("lines.rs") {
                continue;
            }
            let text = std::fs::read_to_string(&p).unwrap();
            for pat in ["tr!(\"", "Text::line(\""] {
                for (i, _) in text.match_indices(pat) {
                    // (`include_str!("` ends the same way.)
                    if text[..i].chars().next_back().is_some_and(|c| c.is_alphanumeric() || c == '_') {
                        continue;
                    }
                    let rest = &text[i + pat.len()..];
                    let id = &rest[..rest.find('"').unwrap()];
                    if !b.lines.contains_key(id) {
                        missing.push(format!("{}: {id}", p.strip_prefix(&src).unwrap().display()));
                    }
                }
            }
        }
        assert!(missing.is_empty(), "lines the code names that the book lacks:\n{}", missing.join("\n"));
    }

    #[test]
    fn a_text_keeps_its_english_and_shows_in_the_language() {
        install();
        let t = Text::data("mission.no_such.title", "The Heist");
        assert_eq!(t.show(), "The Heist");
        assert_eq!(Text::raw("Dez").show(), "Dez");
        // A blank can hold another line; saved and loaded, it stays one.
        let inner = Text::data("game.name", "Grand Theft Freeway-BX");
        let outer = Text { id: String::new(), en: "x".into(), args: vec![("place".into(), inner.clone().into())] };
        let json = serde_json::to_string(&outer).unwrap();
        let back: Text = serde_json::from_str(&json).unwrap();
        assert_eq!(back, outer);
        assert_eq!(english("game.tagline", &[("n", inner.into())]), "Three crooks, one freeway, one perfect job");
    }
}
