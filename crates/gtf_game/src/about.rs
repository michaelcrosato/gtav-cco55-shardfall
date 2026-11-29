//! The About screen: what the game is, the source information (PLAN.md §1 — the same facts as
//! the README and the single-file HTML build) and the credits, a page at a time (L1/R1), each a
//! few rows of big type.

use crate::tr;

/// The About pages, as tabs: their ids (`tabs` gives what the tabs say).
pub const PAGES: [&str; 5] = ["GAME", "SOURCE", "ENGINE", "MADE BY", "CREDITS"];

/// The engine's source (the ENGINE page): the repository, the commit pinned, its title and
/// date, and the workspace's version there.
const REPO: &str = "github.com/michaelcrosato/shardfall";
const COMMIT: &str = "0098196140d279979b622ee4373cf498d95fc9e1";
const TITLE: &str = "Co-op plan on hold (#74)";
const DATE: &str = "2026-10-16";
const VERSION: &str = "0.1.0";

/// The About pages' names as the player reads them, in tab order (`PAGES`).
pub fn tabs() -> Vec<String> {
    vec![
        tr!("about.tab.game"),
        tr!("about.tab.source"),
        tr!("about.tab.engine"),
        tr!("about.tab.made_by"),
        tr!("about.tab.credits"),
    ]
}

/// Page `i`'s heading and rows (wrapping round), in the player's language. A sentence that runs
/// over two rows is one line, `~n~` where the row breaks.
pub fn page(i: usize) -> (String, Vec<String>) {
    let i = i % PAGES.len();
    let lines: Vec<String> = match i {
        0 => vec![tr!("about.game.what"), tr!("about.game.crew"), tr!("about.game.successor"), tr!("about.game.date")],
        1 => vec![
            // (A game's name, its makers and a year: as they are.)
            "~y~Grand Theft Auto V~s~ — Rockstar North / Rockstar Games, 2013.".into(),
            tr!("about.source.platforms"),
        ],
        2 => vec![
            tr!("about.engine.source", repo = REPO, commit = COMMIT, title = TITLE, date = DATE, version = VERSION),
            tr!("about.engine.stack"),
            // (Libraries and their versions: as they are.)
            "egui 0.36 · glam 0.33 · cpal 0.18 · gilrs 0.11".into(),
            tr!("about.engine.route"),
        ],
        3 => vec![
            tr!("about.made.sessions"),
            tr!("about.made.pictures"),
            tr!("about.made.played"),
            tr!("about.made.model"),
            tr!("about.made.effort"),
        ],
        _ => vec![tr!("about.credits.fonts"), tr!("about.credits.motion"), tr!("about.credits.code")],
    };
    let rows = lines.iter().flat_map(|l| l.split("~n~")).map(String::from).collect();
    (tabs().swap_remove(i), rows)
}

/// Every page's lines in turn (the README and the tests read the same facts).
pub fn lines() -> Vec<String> {
    (0..PAGES.len()).flat_map(|i| page(i).1).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pages read as they did before they were lines: the same rows, word for word.
    #[test]
    fn the_pages_keep_their_rows() {
        crate::lines::install();
        assert_eq!(tabs(), PAGES.map(String::from).to_vec());
        let pages: Vec<(String, Vec<String>)> = (0..PAGES.len()).map(page).collect();
        let rows: Vec<usize> = pages.iter().map(|p| p.1.len()).collect();
        assert_eq!(rows, [4, 3, 6, 6, 6], "rows per page: {pages:#?}");
        assert_eq!(pages[2].1[1], "github.com/michaelcrosato/shardfall at 0098196140d279979b622ee4373cf498d95fc9e1");
        assert_eq!(pages[2].1[2], "(\"Co-op plan on hold (#74)\", 2026-10-16), workspace version 0.1.0.");
        assert_eq!(pages[4].1[1], "(The Barlow Project Authors), under the SIL Open Font License 1.1.");
        assert!(lines().iter().all(|l| !l.contains("~n~") && !l.contains('{')), "{:#?}", lines());
    }
}
