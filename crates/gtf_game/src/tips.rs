//! First-time tips (PLAN.md §5.9, M9: tutorial help for first-time actions): the first time the
//! player is wanted, holds a gun, has a full ability meter or swims, a help box says what to
//! do — once each, in the help box's place.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

/// How long a tip stays up (s).
pub const SHOWS: f32 = 9.0;

/// The tips' keys (`text` gives what each says).
pub const TIPS: &[&str] = &["wanted", "gun", "fists", "ability", "swim"];

/// What tip `key` says, in the player's language.
pub fn text(key: &str) -> Option<String> {
    Some(match key {
        "wanted" => crate::tr!("tip.wanted"),
        "gun" => crate::tr!("tip.gun"),
        "fists" => crate::tr!("tip.fists"),
        "ability" => crate::tr!("tip.ability"),
        "swim" => crate::tr!("tip.swim"),
        _ => return None,
    })
}

/// Which tips have been shown, and the one up now (part of the game's state).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Tips {
    pub seen: BTreeSet<String>,
    /// The tip up now and how long it has been up (s).
    pub now: Option<(String, f32)>,
}

impl Tips {
    /// Puts tip `key` up if it has never been shown (and no other is up).
    pub fn offer(&mut self, key: &str) {
        if self.now.is_some() || self.seen.contains(key) || !TIPS.contains(&key) {
            return;
        }
        self.seen.insert(key.to_string());
        self.now = Some((key.to_string(), 0.0));
    }

    /// Ages the tip up now; it goes after `SHOWS` seconds.
    pub fn tick(&mut self, dt: f32) {
        if let Some((_, age)) = &mut self.now {
            *age += dt;
            if *age > SHOWS {
                self.now = None;
            }
        }
    }

    /// The tip up now, as the HUD's help: its text (in the player's language) and age.
    pub fn help(&self) -> Option<(String, f32)> {
        let (key, age) = self.now.as_ref()?;
        text(key).map(|t| (t, *age))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tip_shows_once_and_goes() {
        crate::lines::install();
        let mut t = Tips::default();
        t.offer("gun");
        assert!(t.help().is_some_and(|h| h.0.contains("~btn:l2~")));
        t.offer("wanted");
        assert_eq!(t.now.as_ref().map(|n| n.0.as_str()), Some("gun"), "one at a time");
        t.tick(SHOWS + 0.1);
        assert!(t.help().is_none());
        t.offer("gun");
        assert!(t.help().is_none(), "never twice");
        t.offer("wanted");
        assert!(t.help().is_some());
        t.offer("no such tip");
        assert!(!t.seen.contains("no such tip"));
        assert!(TIPS.iter().all(|k| text(k).is_some()), "every tip has its words");
    }
}
