//! The frontend (PLAN.md §5.9): boot splash → title → main menu → free roam ⇄ pause, with the
//! settings, About and the UI gallery. A small state machine over the controller and the
//! pointer's commands (`ui.focus <id>`, `ui.accept <id>`); it builds each page's `Screen`.
//! Every list wraps, exactly one element has focus, ✕ accepts, ○ backs out, L1/R1 switch tabs.

use glam::Vec2;
use pav_core::InputFrame;
use pav_core::input::pad;
use pav_core::present::*;
use serde::{Deserialize, Serialize};

use crate::pad::{Nav, move_focus, pressed};
use crate::settings::{PAGES as SETTINGS_PAGES, Settings};
use crate::tr;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Page {
    Boot,
    Title,
    Main,
    Settings,
    About,
    Play,
    Pause,
    Gallery,
    /// The game playing itself (the attract loop, `attract.rs`).
    Attract,
    /// The new game's intro cards, or the loading card on the way into play (`cards.rs`).
    Loading,
}

impl Page {
    pub fn name(self) -> &'static str {
        match self {
            Page::Boot => "boot",
            Page::Title => "title",
            Page::Main => "main",
            Page::Settings => "settings",
            Page::About => "about",
            Page::Play => "play",
            Page::Pause => "pause",
            Page::Gallery => "gallery",
            Page::Attract => "attract",
            Page::Loading => "loading",
        }
    }

    /// Pages where the world plays on (and the player's things are live).
    pub fn plays(self) -> bool {
        matches!(self, Page::Play | Page::Attract)
    }

    /// Pages where nobody is playing: the idle timer runs (attract mode after 10 s).
    pub fn idles(self) -> bool {
        matches!(self, Page::Title | Page::Main | Page::Settings | Page::About)
    }
}

/// The pause menu's tabs: their ids (`pause_tabs` gives what the tabs say).
pub const PAUSE_TABS: [&str; 5] = ["MAP", "BRIEF", "STATS", "SETTINGS", "GAME"];

/// The pause menu's tabs as the player reads them, in tab order (`PAUSE_TABS`).
pub fn pause_tabs() -> Vec<String> {
    vec![tr!("pause.tab.map"), tr!("pause.tab.brief"), tr!("pause.tab.stats"), tr!("pause.tab.settings"), tr!("pause.tab.game")]
}

/// Seconds without input on an idle page before the attract loop starts (§5.8).
pub const IDLE_SECONDS: f32 = 10.0;

/// The pause map's blip filters (△ cycles them).
pub const MAP_FILTERS: [&str; 4] = ["ALL", "MISSIONS", "SHOPS", "PLACES"];

/// The map's △ hint for filter `f`: what it shows now.
fn map_filter_hint(f: usize) -> String {
    match f % MAP_FILTERS.len() {
        1 => tr!("pause.map.show.missions"),
        2 => tr!("pause.map.show.shops"),
        3 => tr!("pause.map.show.places"),
        _ => tr!("pause.map.show.all"),
    }
}

/// Whether the map filter `f` shows a blip of this kind (the waypoint always shows).
pub fn map_shows(f: usize, icon: BlipIcon) -> bool {
    use BlipIcon::*;
    let mission = matches!(icon, Letter(_) | Objective | Heist | Activity | Race | Jump);
    let shop = matches!(icon, Shop | Gun | Garage);
    match f % MAP_FILTERS.len() {
        _ if icon == Waypoint => true,
        1 => mission,
        2 => shop,
        3 => !mission && !shop,
        _ => true,
    }
}

/// What a frontend step asks the game to do.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    /// Start playing (free roam).
    Play,
    /// Load the newest save and play.
    Continue,
    /// A fresh game.
    NewGame,
    /// The pause menu's replay list, Load Game, Save Game (at a safehouse), Restart Checkpoint
    /// and Quit Mission.
    Replay,
    Load,
    Save,
    Restart,
    QuitMission,
    /// The settings changed (keep them).
    Settings,
    Quit,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Front {
    pub page: Page,
    /// Where Settings, About and the gallery go back to.
    pub back: Page,
    /// Real seconds on this page (animations, the boot splash).
    pub since: f32,
    pub main: usize,
    pub settings_tab: usize,
    pub settings: usize,
    pub pause_tab: usize,
    pub pause: usize,
    pub stats: usize,
    pub gallery: usize,
    pub nav: Nav,
    /// Seconds without input on an idle page.
    pub idle: f32,
    pub attract_due: bool,
    /// The pause map: cursor, zoom (metres per screen height), legend, waypoint.
    pub map_cursor: Vec2,
    pub map_zoom: f32,
    pub legend: bool,
    pub waypoint: Option<Vec2>,
    /// When the last page change happened (real seconds; fades key off it).
    pub changed_at: f32,
    /// The About page shown, and the pause map's filter (`MAP_FILTERS`).
    #[serde(default)]
    pub about: usize,
    #[serde(default)]
    pub map_filter: usize,
}

impl Default for Front {
    fn default() -> Self {
        Self {
            page: Page::Boot,
            back: Page::Main,
            since: 0.0,
            main: 0,
            settings_tab: 0,
            settings: 0,
            pause_tab: 4,
            pause: 0,
            stats: 0,
            gallery: 0,
            nav: Nav::default(),
            idle: 0.0,
            attract_due: false,
            map_cursor: Vec2::ZERO,
            map_zoom: 360.0,
            legend: false,
            waypoint: None,
            changed_at: 0.0,
            about: 0,
            map_filter: 0,
        }
    }
}

/// What the frontend needs to know about the rest of the game.
pub struct Ctx<'a> {
    pub settings: &'a mut Settings,
    pub has_save: bool,
    pub web: bool,
    pub player: Vec2,
    /// Real seconds since the game started (the UI clock).
    pub now: f32,
    /// What the pause menu's Game tab offers.
    pub game: GameMenu,
    /// The pause map's blips while it is open (its cursor snaps to them).
    pub blips: Vec<Blip>,
    /// A 52in1 round: the hub runs the session, so no pause menu (its map, saves and quitting).
    pub round: bool,
    /// A touch screen with the host's on-screen controller: a tap anywhere moves on from the boot
    /// card and starts from the title, as a press does.
    pub touch: bool,
}

/// What the pause menu's Game tab offers: Restart Checkpoint and Quit Mission on a mission, Save
/// Game at a safehouse (else why not, in the player's language).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GameMenu {
    pub on_mission: bool,
    pub checkpoint: bool,
    pub save: Option<String>,
}

fn item(id: &str, label: String, enabled: bool, note: Option<String>) -> MenuItem {
    MenuItem { id: id.into(), label, value: ItemValue::Button, enabled, note }
}

fn hint(button: PadButton, label: String) -> Prompt {
    Prompt { button, label, hold: None }
}

impl Front {
    pub fn go(&mut self, page: Page, now: f32) {
        if page != self.page {
            // (Browser checks wait for these lines, PLAN §7.4.)
            log::info!("frontend: {}", page.name());
            if matches!(page, Page::Settings | Page::About | Page::Gallery) {
                self.back = self.page;
            }
            self.page = page;
            self.since = 0.0;
            self.idle = 0.0;
            self.nav = Nav::default();
            self.changed_at = now;
        }
    }

    pub fn main_items(&self, has_save: bool, web: bool) -> Vec<MenuItem> {
        let mut items = vec![
            item("continue", tr!("main.continue"), has_save, (!has_save).then(|| tr!("main.continue.none"))),
            item("new_game", tr!("main.new_game"), true, None),
            item("free_roam", tr!("main.free_roam"), true, None),
            item("settings", tr!("main.settings"), true, None),
            item("about", tr!("main.about"), true, None),
        ];
        if !web {
            items.push(item("quit", tr!("main.quit"), true, None));
        }
        items
    }

    fn game_items(g: &GameMenu) -> Vec<MenuItem> {
        let mut v = vec![item("resume", tr!("pause.game.resume"), true, None)];
        if g.on_mission {
            v.push(item("restart", tr!("pause.game.restart"), g.checkpoint, None));
            v.push(item("quit_mission", tr!("pause.game.quit_mission"), true, None));
        }
        v.extend([
            item("save", tr!("pause.game.save"), g.save.is_none(), g.save.clone()),
            item("load", tr!("pause.game.load"), !g.on_mission, None),
            item("replay", tr!("pause.game.replay"), !g.on_mission, Some(tr!("pause.game.replay.note"))),
            item("title", tr!("pause.game.title"), true, None),
        ]);
        v
    }

    fn settings_cards() -> Vec<Card> {
        let blurb = [
            tr!("pause.settings.audio"),
            tr!("pause.settings.display"),
            tr!("pause.settings.hud"),
            tr!("pause.settings.controls"),
            tr!("pause.settings.accessibility"),
        ];
        SETTINGS_PAGES
            .iter()
            .zip(crate::settings::page_names())
            .zip(blurb)
            .map(|((key, name), line)| Card {
                id: key.to_ascii_lowercase(),
                title: name,
                subtitle: None,
                lines: vec![line],
                bars: Vec::new(),
                accent: pav_core::Color::hex("#ff7a3d"),
                icon: Some("settings".into()),
                enabled: true,
            })
            .collect()
    }

    /// One tick of the frontend from the controller and the host's commands. `dt` is real time.
    /// The menu sounds it makes go to `sounds` (bank cues).
    pub fn step(&mut self, input: &InputFrame, ctx: &mut Ctx, dt: f32, sounds: &mut Vec<&'static str>) -> Option<Action> {
        let before =
            (self.page, self.main, self.settings, self.settings_tab, self.pause_tab, self.pause, self.stats, self.gallery);
        let action = self.update(input, ctx, dt);
        let after =
            (self.page, self.main, self.settings, self.settings_tab, self.pause_tab, self.pause, self.stats, self.gallery);
        if after.0 != before.0 {
            let back = pressed(input, pad::EAST) || (before.0 == Page::Pause && after.0 == Page::Play);
            sounds.push(if back { "ui.back" } else { "ui.accept" });
        } else if (after.3, after.4) != (before.3, before.4) {
            sounds.push("ui.tab");
        } else if after != before || action == Some(Action::Settings) {
            sounds.push("ui.move");
        } else if self.page == Page::Pause && self.pause_tab == 0 && pressed(input, pad::SOUTH) {
            sounds.push("ui.accept");
        }
        action
    }

    fn update(&mut self, input: &InputFrame, ctx: &mut Ctx, dt: f32) -> Option<Action> {
        self.since += dt;
        if self.page.idles() {
            if input.activity {
                self.idle = 0.0;
            } else {
                self.idle += dt;
            }
            if self.idle >= IDLE_SECONDS && !self.attract_due {
                // (The game starts the loop: `attract_start`.)
                self.attract_due = true;
                log::info!("attract: {IDLE_SECONDS} s without input on the {} page", self.page.name());
            }
        }
        // The pointer: focus what it is over, accept what it clicks.
        let mut accept_id = None;
        for c in &input.cmds {
            if let Some(id) = c.strip_prefix("ui.focus ") {
                self.focus_id(id, ctx);
            } else if let Some(id) = c.strip_prefix("ui.accept ") {
                self.focus_id(id, ctx);
                accept_id = Some(id.to_string());
            }
        }
        let (dx, dy) = self.nav.step(input, dt);
        let accept = pressed(input, pad::SOUTH) || accept_id.is_some();
        let back = pressed(input, pad::EAST);
        let now = ctx.now;
        match self.page {
            Page::Boot => {
                // (On a touch screen with the on-screen controller a tap anywhere is a press here
                // too: the boot card shows while the city loads, longer on a slow device.)
                let tapped = ctx.touch && input.activity;
                if self.since > 2.6 || crate::pad::any_pressed(input) || accept_id.is_some() || tapped {
                    self.go(Page::Title, now);
                }
            }
            Page::Title => {
                let tapped = ctx.touch && input.activity;
                if self.since > 0.3 && (crate::pad::any_pressed(input) || accept_id.is_some() || tapped) {
                    self.go(Page::Main, now);
                }
            }
            Page::Main => {
                let items = self.main_items(ctx.has_save, ctx.web);
                // (Never resting on a greyed-out item: Continue without a save.)
                if !items.get(self.main).is_some_and(|i| i.enabled) {
                    self.main = items.iter().position(|i| i.enabled).unwrap_or(0);
                }
                self.main = move_focus(self.main, items.len(), dy, |i| items[i].enabled);
                if back {
                    self.go(Page::Title, now);
                } else if accept && items[self.main].enabled {
                    match items[self.main].id.as_str() {
                        // (Into play through the loading cards: the game moves on from them.)
                        "continue" => {
                            self.go(Page::Loading, now);
                            return Some(Action::Continue);
                        }
                        "new_game" => {
                            self.go(Page::Loading, now);
                            return Some(Action::NewGame);
                        }
                        "free_roam" => {
                            self.go(Page::Loading, now);
                            return Some(Action::Play);
                        }
                        "settings" => self.go(Page::Settings, now),
                        "about" => {
                            self.about = 0;
                            self.go(Page::About, now);
                        }
                        "quit" => return Some(Action::Quit),
                        _ => {}
                    }
                }
            }
            Page::Settings => {
                if pressed(input, pad::L1) || pressed(input, pad::R1) {
                    let d = if pressed(input, pad::R1) { 1 } else { -1 };
                    self.settings_tab = (self.settings_tab as i32 + d).rem_euclid(SETTINGS_PAGES.len() as i32) as usize;
                    self.settings = 0;
                }
                let items = ctx.settings.items(self.settings_tab, ctx.web);
                self.settings = move_focus(self.settings, items.len(), dy, |_| true);
                let id = items[self.settings.min(items.len() - 1)].id.clone();
                let change = if dx != 0 {
                    ctx.settings.adjust(&id, dx)
                } else if accept {
                    ctx.settings.adjust(&id, 0)
                } else {
                    false
                };
                if back {
                    let to = self.back;
                    self.go(to, now);
                }
                if change {
                    return Some(Action::Settings);
                }
            }
            Page::About => {
                let n = crate::about::PAGES.len() as i32;
                let d = (pressed(input, pad::R1) as i32 - pressed(input, pad::L1) as i32)
                    + dx
                    + (accept && accept_id.is_none()) as i32;
                self.about = (self.about as i32 + d).rem_euclid(n) as usize;
                if back {
                    let to = self.back;
                    self.go(to, now);
                }
            }
            Page::Gallery => {
                let n = crate::gallery::PAGES.len() as i32;
                let d = (pressed(input, pad::R1) as i32 - pressed(input, pad::L1) as i32) + dx;
                self.gallery = (self.gallery as i32 + d).rem_euclid(n) as usize;
                if back {
                    let to = self.back;
                    self.go(to, now);
                }
            }
            // (The loop and the cards are the game's: `attract.rs`, `cards.rs`.)
            Page::Attract | Page::Loading => {}
            Page::Play if ctx.round => {}
            Page::Play => {
                if pressed(input, pad::START) {
                    self.go(Page::Pause, now);
                    self.map_cursor = ctx.player;
                } else if pressed(input, pad::TOUCHPAD) || pressed(input, pad::SELECT) {
                    self.go(Page::Pause, now);
                    self.pause_tab = 0;
                    self.map_cursor = ctx.player;
                }
            }
            Page::Pause => {
                if pressed(input, pad::L1) || pressed(input, pad::R1) {
                    let d = if pressed(input, pad::R1) { 1 } else { -1 };
                    self.pause_tab = (self.pause_tab as i32 + d).rem_euclid(PAUSE_TABS.len() as i32) as usize;
                    self.pause = 0;
                }
                if pressed(input, pad::START) || (back && self.pause_tab != 0) {
                    self.go(Page::Play, now);
                    return None;
                }
                match self.pause_tab {
                    0 => {
                        // The map: the stick pans the cursor, L2/R2 zoom, ✕ sets a waypoint.
                        let s = input.pad.stick_l + Vec2::new(dx as f32, -dy as f32);
                        self.map_cursor += Vec2::new(s.x, -s.y) * self.map_zoom * 0.6 * dt;
                        let zoom = input.pad.r2 - input.pad.l2;
                        self.map_zoom = (self.map_zoom * (1.0 - zoom * 1.5 * dt)).clamp(40.0, 600.0);
                        if accept {
                            self.waypoint = if self.waypoint.is_some_and(|w| w.distance(self.map_cursor) < 4.0) {
                                None
                            } else {
                                Some(self.map_cursor)
                            };
                        }
                        if pressed(input, pad::WEST) {
                            self.legend = !self.legend;
                        }
                        if pressed(input, pad::NORTH) {
                            self.map_filter = (self.map_filter + 1) % MAP_FILTERS.len();
                        }
                        // Let go of the stick near a blip and the cursor settles on it.
                        if s.length() < 0.1 {
                            let reach = self.map_zoom * 0.05;
                            let near = ctx
                                .blips
                                .iter()
                                .filter(|b| map_shows(self.map_filter, b.icon))
                                .map(|b| b.pos)
                                .min_by(|a, b| a.distance(self.map_cursor).total_cmp(&b.distance(self.map_cursor)));
                            if let Some(b) = near.filter(|b| b.distance(self.map_cursor) < reach) {
                                self.map_cursor = self.map_cursor.lerp(b, (dt * 12.0).min(1.0));
                            }
                        }
                        if back {
                            self.go(Page::Play, now);
                        }
                    }
                    // (The protagonists, then completion and the activities.)
                    2 => self.stats = move_focus(self.stats, 5, dx, |_| true),
                    3 => {
                        self.pause = move_focus(self.pause, SETTINGS_PAGES.len(), dx + dy, |_| true);
                        if accept {
                            self.settings_tab = self.pause;
                            self.settings = 0;
                            self.go(Page::Settings, now);
                        }
                    }
                    4 => {
                        let items = Self::game_items(&ctx.game);
                        self.pause = move_focus(self.pause, items.len(), dy, |i| items[i].enabled);
                        if accept && items[self.pause.min(items.len() - 1)].enabled {
                            match items[self.pause.min(items.len() - 1)].id.as_str() {
                                "resume" => self.go(Page::Play, now),
                                "quit_mission" => {
                                    self.go(Page::Play, now);
                                    return Some(Action::QuitMission);
                                }
                                "restart" => {
                                    self.go(Page::Play, now);
                                    return Some(Action::Restart);
                                }
                                "save" => {
                                    self.go(Page::Play, now);
                                    return Some(Action::Save);
                                }
                                "replay" => {
                                    self.go(Page::Play, now);
                                    return Some(Action::Replay);
                                }
                                "load" => {
                                    self.go(Page::Play, now);
                                    return Some(Action::Load);
                                }
                                "title" => self.go(Page::Title, now),
                                _ => {}
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        None
    }

    /// Focuses the element `id` on this page (the pointer is over it); `tab:<n>` switches tabs.
    fn focus_id(&mut self, id: &str, ctx: &Ctx) {
        if let Some(n) = id.strip_prefix("tab:").and_then(|n| n.parse::<usize>().ok()) {
            match self.page {
                Page::Pause if n < PAUSE_TABS.len() => {
                    self.pause_tab = n;
                    self.pause = 0;
                }
                Page::Settings if n < SETTINGS_PAGES.len() => {
                    self.settings_tab = n;
                    self.settings = 0;
                }
                Page::About if n < crate::about::PAGES.len() => self.about = n,
                _ => {}
            }
            return;
        }
        let find = |items: &[MenuItem]| items.iter().position(|i| i.id == id && i.enabled);
        match self.page {
            Page::Main => {
                if let Some(i) = find(&self.main_items(ctx.has_save, ctx.web)) {
                    self.main = i;
                }
            }
            Page::Settings => {
                if let Some(i) = find(&ctx.settings.items(self.settings_tab, ctx.web)) {
                    self.settings = i;
                }
            }
            Page::Pause => match self.pause_tab {
                3 => {
                    if let Some(i) = Self::settings_cards().iter().position(|c| c.id == id) {
                        self.pause = i;
                    }
                }
                4 => {
                    if let Some(i) = find(&Self::game_items(&ctx.game)) {
                        self.pause = i;
                    }
                }
                _ => {}
            },
            _ => {}
        }
    }

    /// The page's full-screen `Screen` (None while playing). `stats` is the stats page's cards,
    /// `brief` the BRIEF tab, `game` what the GAME tab offers.
    #[allow(clippy::too_many_arguments)]
    pub fn screen(
        &self,
        settings: &Settings,
        has_save: bool,
        web: bool,
        player: Vec2,
        blips: &[Blip],
        route: &[Vec2],
        stats: CardRow,
        brief: TextCard,
        game: GameMenu,
    ) -> Option<Screen> {
        let s = |id: &str, title: String, body: ScreenBody, backdrop: Backdrop, hints: Vec<Prompt>| Screen {
            id: id.into(),
            title,
            tabs: Vec::new(),
            tab: 0,
            hints,
            body,
            backdrop,
        };
        let select_back = || vec![hint(PadButton::South, tr!("menu.hint.select")), hint(PadButton::East, tr!("menu.hint.back"))];
        // (The logo is the game's name and the caption the city's: names, as they are.)
        let logo = || "GRAND THEFT FREEWAY".to_string();
        let city = || Some("PALOMA BAY · BX".to_string());
        Some(match self.page {
            Page::Play | Page::Gallery | Page::Attract | Page::Loading => return None,
            Page::Boot => {
                let (title, caption) =
                    if self.since < 1.3 { ("PAVILION".to_string(), Some(tr!("boot.engine"))) } else { (logo(), city()) };
                let card = TitleCard { prompt: None, menu: None, caption, small_logo: false };
                s("boot", title, ScreenBody::Title(card), Backdrop::Solid, Vec::new())
            }
            Page::Title => {
                let card =
                    TitleCard { prompt: Some(tr!("title.press_any_button")), menu: None, caption: city(), small_logo: false };
                s("title", logo(), ScreenBody::Title(card), Backdrop::Clear, Vec::new())
            }
            Page::Main => {
                let menu = MenuList { items: self.main_items(has_save, web), focus: self.main };
                // (The kit's title layout with a menu: the logo smaller, the list under it.)
                let card = TitleCard { prompt: None, menu: Some(menu), caption: city(), small_logo: false };
                s("main", logo(), ScreenBody::Title(card), Backdrop::Clear, select_back())
            }
            Page::Settings => {
                let menu = MenuList { items: settings.items(self.settings_tab, web), focus: self.settings };
                let mut screen = s(
                    &format!("settings/{}", SETTINGS_PAGES[self.settings_tab].to_ascii_lowercase()),
                    tr!("settings.title"),
                    ScreenBody::Menu(menu),
                    Backdrop::Dim,
                    vec![
                        hint(PadButton::Left, tr!("menu.hint.adjust")),
                        hint(PadButton::South, tr!("menu.hint.change")),
                        hint(PadButton::East, tr!("menu.hint.back")),
                    ],
                );
                screen.tabs = crate::settings::page_names();
                screen.tab = self.settings_tab;
                screen
            }
            Page::About => {
                let i = self.about % crate::about::PAGES.len();
                let (heading, lines) = crate::about::page(i);
                let id = format!("about/{}", crate::about::PAGES[i].to_ascii_lowercase().replace(' ', "_"));
                let hints = vec![hint(PadButton::South, tr!("menu.hint.next")), hint(PadButton::East, tr!("menu.hint.back"))];
                let mut screen = s(&id, tr!("about.title"), ScreenBody::Text(TextCard { heading, lines }), Backdrop::Dim, hints);
                screen.tabs = crate::about::tabs();
                screen.tab = i;
                screen
            }
            Page::Pause => {
                let (body, backdrop, hints) = match self.pause_tab {
                    0 => (
                        ScreenBody::Map(MapView {
                            center: self.map_cursor,
                            zoom: self.map_zoom,
                            cursor: self.map_cursor,
                            legend: self.legend,
                            blips: blips
                                .iter()
                                .filter(|b| map_shows(self.map_filter, b.icon))
                                .cloned()
                                .chain(self.waypoint.map(|w| Blip {
                                    pos: w,
                                    icon: BlipIcon::Waypoint,
                                    color: pav_core::Color::hex("#ff3e8a"),
                                    label: Some(tr!("pause.map.waypoint")),
                                    clamp: true,
                                    height: 0,
                                    pulse: false,
                                }))
                                .collect(),
                            route: if route.len() >= 2 {
                                route.to_vec()
                            } else {
                                self.waypoint.map(|w| vec![player, w]).unwrap_or_default()
                            },
                            selected: blips
                                .iter()
                                .filter(|b| map_shows(self.map_filter, b.icon))
                                .find(|b| b.pos.distance(self.map_cursor) < self.map_zoom * 0.04)
                                .and_then(|b| b.label.clone()),
                        }),
                        Backdrop::Solid,
                        vec![
                            hint(PadButton::South, tr!("pause.map.hint.waypoint")),
                            hint(PadButton::West, tr!("pause.map.hint.legend")),
                            hint(PadButton::North, map_filter_hint(self.map_filter)),
                            hint(PadButton::R2, tr!("pause.map.hint.zoom")),
                            hint(PadButton::East, tr!("menu.hint.back")),
                        ],
                    ),
                    1 => (ScreenBody::Text(brief), Backdrop::Dim, vec![hint(PadButton::East, tr!("menu.hint.resume"))]),
                    2 => (ScreenBody::Cards(stats), Backdrop::Dim, vec![hint(PadButton::East, tr!("menu.hint.resume"))]),
                    3 => (
                        ScreenBody::Cards(CardRow { cards: Self::settings_cards(), focus: self.pause }),
                        Backdrop::Dim,
                        vec![hint(PadButton::South, tr!("menu.hint.open")), hint(PadButton::East, tr!("menu.hint.resume"))],
                    ),
                    _ => (
                        ScreenBody::Menu(MenuList { items: Self::game_items(&game), focus: self.pause }),
                        Backdrop::Dim,
                        vec![hint(PadButton::South, tr!("menu.hint.select")), hint(PadButton::East, tr!("menu.hint.resume"))],
                    ),
                };
                let mut screen = s(
                    &format!("pause/{}", PAUSE_TABS[self.pause_tab].to_ascii_lowercase()),
                    tr!("pause.title"),
                    body,
                    backdrop,
                    hints,
                );
                screen.tabs = pause_tabs();
                screen.tab = self.pause_tab;
                screen
            }
        })
    }

    /// The fade over a page change: black at the change, clear after `secs`.
    pub fn fade(&self, now: f32, secs: f32) -> f32 {
        (1.0 - (now - self.changed_at) / secs).clamp(0.0, 1.0)
    }

    /// Fades the picture in from black again (a respawn).
    pub fn fade_in(&mut self, now: f32) {
        self.changed_at = now;
    }
}
