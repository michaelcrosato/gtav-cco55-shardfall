//! A round on the AI Hub (Session Protocol v1, docs/AI_HUB.md), the app's side: joining,
//! building the round's world, holding it until the hub's clock reaches 0, reporting progress
//! and the result, and showing the other players.
//!
//! - Parallel: each copy plays its own copy of the round from the same start.
//! - Ghost: the same, and each copy sends its hero (where it is, its pose) about ten times a
//!   second; the others' heroes are drawn where they are when they're on the same depth. They
//!   are view objects only, so they never touch this copy's world.
//! - Shared world: `crate::coop` (several heroes in one world, kept in lockstep), co-op or versus.
//! - Moments: each load plays one short moment (`pav_core::arpg::moments`), the same on every
//!   copy; the copy reports whether its player cleared it, then holds still.
//! - A hook game (`pav_core::games`, E15) plays the same rounds through its own scenes
//!   (`RoundScene`: `<key>/round/<mode>/<seat>`, `<key>/moment/<id>`) and reports its standing
//!   each frame (`RenderFrame::round`): the score and its label, the stats, a moment's outcome,
//!   and what its ghost is (a hero, a car) and how the others' are drawn.

use std::collections::BTreeMap;
use std::sync::Arc;

use glam::{Quat, Vec3};
use pav_core::frame::{RenderFrame, RenderObject};
use pav_core::puppet::{PuppetDef, PuppetState};
use serde::{Deserialize, Serialize};

use crate::hub::{self, Event, Info};

/// Where the round is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// Waiting for the hub's info.
    Joining,
    /// Built and ready: waiting for the start.
    Waiting,
    /// The start came: counting down to play.
    Countdown,
    Playing,
    /// Time is up (the result is in), waiting for the end.
    Over,
    /// The round is over: no input, no sound, nothing sent.
    Ended,
}

/// Another player's hero, as last heard.
pub struct Ghost {
    pub name: String,
    pub color: egui::Color32,
    def: Option<Arc<PuppetDef>>,
    feet_offset: f32,
    /// Where they are: a place code (`Place::code`, or a hook game's `RoundView::place`).
    pub place: u32,
    /// A hook game's ghost: what it shows as (`RoundView::ghost`'s kind) and which way it faces.
    kind: String,
    rot: Quat,
    target_rot: Quat,
    /// Shown position (smoothed toward `target`), and the last reported one.
    pub pos: Vec3,
    target: Vec3,
    state: PuppetState,
    /// The walk cycle's speed, from the last two reports.
    phase_rate: f32,
    heard_at: f64,
    seen: bool,
}

/// A ghost's report.
#[derive(Default, Serialize, Deserialize)]
struct Report {
    /// Kind: "g" (where and how), "look" (the hero's look, once).
    k: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pl: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    p: Option<[f32; 3]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    s: Option<PuppetState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    def: Option<PuppetDef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    fo: Option<f32>,
    /// A hook game's ghost: its kind and rotation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    kd: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    q: Option<[f32; 4]>,
}

/// The seat colours the hub uses.
pub fn seat_color(id: u32) -> egui::Color32 {
    match id % 4 {
        0 => egui::Color32::from_rgb(0xe8, 0x44, 0x3a),
        1 => egui::Color32::from_rgb(0x3b, 0x82, 0xf6),
        2 => egui::Color32::from_rgb(0x22, 0xc5, 0x5e),
        _ => egui::Color32::from_rgb(0xf5, 0xb7, 0x00),
    }
}

/// What the app should do this frame.
#[derive(Default)]
pub struct RoundOut {
    /// Build the round's world: seed and the hero's character.
    pub build: Option<(u64, &'static str)>,
    /// Build the shared world (every player's hero) from this seed (`Round::coop`).
    pub build_shared: Option<u64>,
    /// Build this moment from the seed.
    pub build_moment: Option<(String, u64)>,
    /// A hook game's round: build this scene from the seed (`RoundScene::scene`).
    pub build_scene: Option<(String, u64)>,
    /// Hold the world still.
    pub hold: bool,
    /// Let the player steer.
    pub input: bool,
    /// The round ended: silence.
    pub silent: bool,
}

pub struct Round {
    pub info: Option<Info>,
    pub phase: Phase,
    pub end_reason: String,
    built: bool,
    reported: bool,
    clock: f64,
    last_progress: f64,
    last_send: f64,
    look_sent: bool,
    pub ghosts: BTreeMap<u32, Ghost>,
    /// This player's depth and kills.
    pub standing: (u32, u64),
    /// Milliseconds on the hub's clock (negative in the countdown).
    pub hub_time: f64,
    /// A shared world (`crate::coop`).
    pub coop: Option<crate::coop::Coop>,
    /// Time is up in a shared world: the host finishes the round.
    pub finish_due: bool,
    /// The players' names arrived: the app loads the fonts their scripts need.
    pub fonts_due: bool,
    /// Moments: the moment as last seen, and whether the hero was down.
    moment: Option<pav_core::arpg::moments::MomentView>,
    hero_down: bool,
    /// A hook game's key (`pav_core::games`): its rounds are its own scenes, and its standing
    /// comes from `RenderFrame::round` (None: Shardfall's rounds).
    hook: Option<&'static str>,
    /// A hook game's standing, as last seen.
    view: Option<std::sync::Arc<pav_core::games::RoundView>>,
    /// A hook game's ghosts copy these: the object each look (`RoundView::looks`) was last drawn
    /// as. Kept because a frame leaves out what it doesn't draw (a hero in a car), and the other
    /// players on foot still show while this one drives.
    templates: BTreeMap<String, RenderObject>,
}

impl Round {
    pub fn new() -> Self {
        Self {
            info: None,
            phase: Phase::Joining,
            end_reason: String::new(),
            built: false,
            reported: false,
            clock: 0.0,
            last_progress: -10.0,
            last_send: -10.0,
            look_sent: false,
            ghosts: BTreeMap::new(),
            standing: (1, 0),
            hub_time: f64::NEG_INFINITY,
            coop: None,
            finish_due: false,
            fonts_due: false,
            moment: None,
            hero_down: false,
            hook: pav_core::games::find(crate::config::get().default_scene).map(|e| e.key),
            view: None,
            templates: BTreeMap::new(),
        }
    }

    /// The round ended for good: the app stops.
    pub fn ended(&self) -> bool {
        self.phase == Phase::Ended
    }

    /// Before the start: the hub's card is over the game, so it needs few frames (and other
    /// players' copies may still be loading on the same machine).
    pub fn idle(&self) -> bool {
        matches!(self.phase, Phase::Joining | Phase::Waiting)
    }

    /// The round's world is built: the round can start (`ready`, once, with no key press).
    pub fn built(&mut self) {
        if !self.built {
            self.built = true;
            self.phase = Phase::Waiting;
            hub::ready();
        }
    }

    /// One frame: the hub's events, the clock, reports. `frame` is the newest render frame.
    pub fn update(&mut self, frame: &RenderFrame, dt: f32) -> RoundOut {
        self.clock += dt as f64;
        let mut out = RoundOut::default();
        if self.info.is_none() {
            if let Some(info) = hub::info() {
                log::info!("round {}: {} players, mode {}, seed {}", info.round, info.players.len(), info.mode, info.seed);
                let seat = info.players.iter().position(|p| p.id == info.me).unwrap_or(0);
                if let Some(key) = self.hook {
                    // A hook game: a moment, or each player's own copy of the same start (a
                    // shared world is Shardfall's: a hook game plays it as parallel).
                    use pav_core::games::RoundScene;
                    let scene = match (&info.moment, info.moments()) {
                        (Some(id), true) => RoundScene::Moment { id: id.clone() },
                        _ => RoundScene::Round {
                            mode: if info.ghost() { "ghost".into() } else { "parallel".into() },
                            seat: seat as u32,
                        },
                    };
                    out.build_scene = Some((scene.scene(key), info.seed));
                } else if info.shared() {
                    self.coop = Some(crate::coop::Coop::new(&info));
                    out.build_shared = Some(info.seed);
                } else if info.moments() {
                    let id = info.moment.clone().unwrap_or_else(|| pav_core::arpg::moments::MOMENTS[0].id.to_string());
                    out.build_moment = Some((id, info.seed));
                } else {
                    out.build = Some((info.seed, pav_core::arpg::round::SEAT_CHARACTERS[seat % 4]));
                }
                for p in info.players.iter().filter(|p| p.id != info.me && info.ghost()) {
                    self.ghosts.insert(
                        p.id,
                        Ghost {
                            name: p.name.clone(),
                            color: info.color(p.id),
                            def: None,
                            feet_offset: 0.9,
                            place: u32::MAX,
                            kind: String::new(),
                            rot: Quat::IDENTITY,
                            target_rot: Quat::IDENTITY,
                            pos: Vec3::ZERO,
                            target: Vec3::ZERO,
                            state: PuppetState::default(),
                            phase_rate: 0.0,
                            heard_at: -10.0,
                            seen: false,
                        },
                    );
                }
                self.info = Some(info);
                self.fonts_due = true;
            }
            out.hold = true;
            return out;
        }
        if self.hook.is_some() {
            if let Some(v) = &frame.round {
                self.view = Some(v.clone());
            }
        } else if let Some(g) = &frame.game {
            let depth = match g.place {
                pav_core::arpg::Place::Level(n) => n,
                _ => 0,
            };
            self.standing = (depth, g.hero.as_ref().map(|h| h.kills).unwrap_or(0));
            if g.moment.is_some() {
                self.moment = g.moment.clone();
                self.hero_down = g.hero.as_ref().is_none_or(|h| h.dead);
            }
        }
        for e in hub::events() {
            self.event(e);
        }
        self.hub_time = hub::time();
        if self.phase == Phase::Countdown && self.hub_time >= 0.0 {
            self.phase = Phase::Playing;
        }
        let info = self.info.clone().unwrap_or_default();
        // Progress from the moment this copy is ready: the hub shows it on the scoreboard.
        let live = matches!(self.phase, Phase::Waiting | Phase::Countdown | Phase::Playing);
        if live && (info.parallel() || info.ghost()) && self.clock - self.last_progress >= 1.0 {
            self.last_progress = self.clock;
            if self.hook.is_some() {
                if let Some(v) = &self.view {
                    hub::progress(v.score, &v.label);
                }
            } else {
                let (depth, kills) = self.standing;
                let label = pav_core::lines::logical("session.progress", &[("depth", depth.into()), ("kills", kills.into())]);
                hub::progress(pav_core::arpg::round::score(depth, kills), &label);
            }
        }
        if info.ghost() && live {
            self.send_ghost(frame);
        }
        self.smooth_ghosts(dt);
        // Moments: the outcome is reported once, when the game decides it; then the world
        // holds still (no game-over screen, no next moment: the hub deals that).
        let mut decided = false;
        if info.moments() {
            hub::moment_standing(self.moment_won());
            decided = match self.hook {
                Some(_) => self.view.as_ref().is_some_and(|v| v.outcome.is_some()),
                None => self.moment.as_ref().is_some_and(|m| m.outcome.is_some()),
            };
            if decided && self.phase == Phase::Playing {
                self.report();
            }
        }
        // A shared world steps by the host's ticks (`coop`), never by the clock.
        out.hold = !matches!(self.phase, Phase::Playing) || self.coop.is_some() || decided;
        out.input = self.phase == Phase::Playing && !decided;
        out.silent = self.phase == Phase::Ended;
        out
    }

    fn event(&mut self, e: Event) {
        match e {
            Event::Start { in_ms } => {
                log::info!("round starts in {in_ms} ms");
                if matches!(self.phase, Phase::Joining | Phase::Waiting) {
                    self.phase = Phase::Countdown;
                }
            }
            Event::Message { data, from } => self.message(data, from),
            Event::Leave { id, reason } => {
                log::info!("player {id} left ({reason})");
                self.ghosts.remove(&id);
                if let Some(c) = self.coop.as_mut() {
                    c.leave(id);
                }
            }
            Event::TimeUp { grace_ms } => {
                log::info!("time is up ({grace_ms} ms to report)");
                self.finish_due = self.coop.is_some();
                self.report();
                if self.phase != Phase::Ended {
                    self.phase = Phase::Over;
                }
            }
            Event::End { reason, .. } => {
                log::info!("round ended: {reason}");
                self.end_reason = reason;
                self.phase = Phase::Ended;
            }
        }
    }

    /// Moments: whether the player has cleared the moment, or would if it ended now (a moment
    /// to survive is cleared at time-up by a hero still standing).
    fn moment_won(&self) -> bool {
        use pav_core::arpg::moments::Goal;
        if self.hook.is_some() {
            return self.view.as_ref().is_some_and(|v| v.outcome.unwrap_or(v.holds));
        }
        match &self.moment {
            Some(m) => m.outcome.unwrap_or(m.goal == Goal::Survive && !self.hero_down),
            None => false,
        }
    }

    /// This player's result, once. Parallel and ghost: the depth reached, then kills. Moments:
    /// cleared or not, and when.
    fn report(&mut self) {
        if self.reported || self.info.as_ref().is_none_or(|i| i.shared()) {
            return;
        }
        self.reported = true;
        if self.info.as_ref().is_some_and(|i| i.moments()) {
            hub::result(&serde_json::json!({ "won": self.moment_won(), "time": hub::time().max(0.0) }));
            return;
        }
        if self.hook.is_some() {
            let v = self.view.clone().unwrap_or_default();
            let stats: serde_json::Map<String, serde_json::Value> =
                v.stats.iter().take(6).map(|(k, n)| (k.clone(), serde_json::json!(n))).collect();
            hub::result(&serde_json::json!({ "score": v.score, "stats": stats }));
            return;
        }
        let (depth, kills) = self.standing;
        let depth_label = pav_core::lines::logical("session.stat.depth", &[]);
        let kills_label = pav_core::lines::logical("session.stat.kills", &[]);
        hub::result(&serde_json::json!({
            "score": pav_core::arpg::round::score(depth, kills),
            "stats": { depth_label: depth, kills_label: kills },
        }));
    }

    fn message(&mut self, data: serde_json::Value, from: u32) {
        if let Some(c) = self.coop.as_mut() {
            c.message(&data, from);
            return;
        }
        let Ok(r) = serde_json::from_value::<Report>(data) else { return };
        let now = self.clock;
        let Some(g) = self.ghosts.get_mut(&from) else { return };
        match r.k.as_str() {
            "look" => {
                g.def = r.def.map(Arc::new);
                if let Some(fo) = r.fo {
                    g.feet_offset = fo;
                }
            }
            "g" if r.kd.is_some() => {
                // A hook game's ghost: a kind, a place, where and which way (a hero's pose too).
                let (Some(pl), Some(p), Some(kd)) = (r.pl, r.p, r.kd) else { return };
                let p = Vec3::from(p);
                let q = r.q.map(Quat::from_array).unwrap_or(Quat::IDENTITY).normalize();
                if !g.seen || pl != g.place || kd != g.kind || g.target.distance(p) > 6.0 {
                    g.pos = p;
                    g.rot = q;
                }
                if let Some(s) = r.s {
                    let gap = (now - g.heard_at).clamp(0.02, 1.0) as f32;
                    let mut dp = s.phase - g.state.phase;
                    if dp < 0.0 {
                        dp += 1.0;
                    }
                    g.phase_rate = if g.seen { (dp / gap).clamp(0.0, 4.0) } else { 0.0 };
                    g.state = s;
                }
                g.place = pl;
                g.kind = kd;
                g.target = p;
                g.target_rot = q;
                g.heard_at = now;
                g.seen = true;
            }
            "g" => {
                let (Some(pl), Some(p), Some(s)) = (r.pl, r.p, r.s) else { return };
                let p = Vec3::from(p);
                if !g.seen || pl != g.place || g.target.distance(p) > 6.0 {
                    // A first report, another place, or a jump (travel, respawn): snap.
                    g.pos = p;
                }
                let gap = (now - g.heard_at).clamp(0.02, 1.0) as f32;
                let mut dp = s.phase - g.state.phase;
                if dp < 0.0 {
                    dp += 1.0;
                }
                g.phase_rate = if g.seen { (dp / gap).clamp(0.0, 4.0) } else { 0.0 };
                g.place = pl;
                g.target = p;
                g.state = s;
                g.heard_at = now;
                g.seen = true;
            }
            _ => {}
        }
    }

    /// Ghost: this hero's look (once) and where it is and how it moves (ten times a second).
    fn send_ghost(&mut self, frame: &RenderFrame) {
        if self.hook.is_some() {
            self.send_hook_ghost(frame);
            return;
        }
        let Some(pid) = frame.player else { return };
        let Some(me) = frame.objects.iter().find(|o| o.id == pid) else { return };
        let Some(puppet) = &me.puppet else { return };
        let place = frame.game.as_ref().map(|g| g.place.code()).unwrap_or(0);
        if !self.look_sent {
            let def = puppet.def.as_deref().cloned().unwrap_or_else(|| frame.puppet_def.clone());
            let r = Report { k: "look".into(), def: Some(def), fo: Some(puppet.feet_offset), ..Report::default() };
            self.look_sent = hub::send(&serde_json::to_value(&r).unwrap_or_default(), None, true);
        }
        if self.clock - self.last_send < 0.1 {
            return;
        }
        self.last_send = self.clock;
        let r = Report { k: "g".into(), pl: Some(place), p: Some(me.pos.to_array()), s: Some(puppet.state), ..Report::default() };
        hub::send(&serde_json::to_value(&r).unwrap_or_default(), None, false);
    }

    /// A hook game's ghost: the object its standing names (a hero, a car), its look when a
    /// hero's (once), and ten times a second its place, position, rotation and pose.
    fn send_hook_ghost(&mut self, frame: &RenderFrame) {
        let Some(v) = &frame.round else { return };
        let Some((kind, id)) = &v.ghost else { return };
        let Some(me) = frame.objects.iter().find(|o| o.id == *id) else { return };
        if !self.look_sent
            && let Some(puppet) = &me.puppet
        {
            let def = puppet.def.as_deref().cloned().unwrap_or_else(|| frame.puppet_def.clone());
            let r = Report { k: "look".into(), def: Some(def), fo: Some(puppet.feet_offset), ..Report::default() };
            self.look_sent = hub::send(&serde_json::to_value(&r).unwrap_or_default(), None, true);
        }
        if self.clock - self.last_send < 0.1 {
            return;
        }
        self.last_send = self.clock;
        let r = Report {
            k: "g".into(),
            pl: Some(v.place),
            p: Some(me.pos.to_array()),
            s: me.puppet.as_ref().map(|p| p.state),
            kd: Some(kind.clone()),
            q: Some(me.rot.to_array()),
            ..Report::default()
        };
        hub::send(&serde_json::to_value(&r).unwrap_or_default(), None, false);
    }

    fn smooth_ghosts(&mut self, dt: f32) {
        let k = 1.0 - (-dt * 12.0).exp();
        for g in self.ghosts.values_mut() {
            g.pos += (g.target - g.pos) * k;
            g.rot = g.rot.slerp(g.target_rot, k);
            g.state.phase = (g.state.phase + g.phase_rate * dt).fract();
            g.state.time += dt;
        }
    }

    /// The other players' heroes on this depth, as objects to draw (copied from this player's
    /// own hero, so they look and light the same).
    pub fn ghost_objects(&mut self, frame: &RenderFrame) -> Vec<RenderObject> {
        if self.hook.is_some() {
            return self.hook_ghost_objects(frame);
        }
        let Some(pid) = frame.player else { return Vec::new() };
        let Some(me) = frame.objects.iter().find(|o| o.id == pid) else { return Vec::new() };
        let place = frame.game.as_ref().map(|g| g.place.code()).unwrap_or(0);
        let mut out = Vec::new();
        for (id, g) in &self.ghosts {
            if !g.seen || g.place != place {
                continue;
            }
            let mut o = me.clone();
            o.id = pav_core::EntityId(u32::MAX - 16 - id);
            o.pos = g.pos;
            if let Some(p) = o.puppet.as_mut() {
                p.state = g.state;
                p.feet_offset = g.feet_offset;
                p.def = Some(g.def.clone().unwrap_or_else(|| Arc::new(frame.puppet_def.clone())));
                p.tint = Some(([g.color.r() as f32 / 255.0, g.color.g() as f32 / 255.0, g.color.b() as f32 / 255.0], 0.18));
            }
            out.push(o);
        }
        out
    }

    /// A hook game's ghosts in this place: each a copy of the object its standing draws that
    /// kind as (`RoundView::looks`), where the other player is, tinted their seat's colour
    /// when it is a hero.
    fn hook_ghost_objects(&mut self, frame: &RenderFrame) -> Vec<RenderObject> {
        let Some(v) = &frame.round else { return Vec::new() };
        for (kind, look) in &v.looks {
            if let Some(o) = frame.objects.iter().find(|o| o.id == *look) {
                self.templates.insert(kind.clone(), o.clone());
            }
        }
        let mut out = Vec::new();
        for (id, g) in &self.ghosts {
            if !g.seen || g.place != v.place {
                continue;
            }
            let Some(template) = self.templates.get(&g.kind) else { continue };
            let mut o = template.clone();
            o.id = pav_core::EntityId(u32::MAX - 16 - id);
            o.pos = g.pos;
            o.rot = g.rot;
            if let Some(p) = o.puppet.as_mut() {
                p.state = g.state;
                p.feet_offset = g.feet_offset;
                if let Some(def) = &g.def {
                    p.def = Some(def.clone());
                }
                p.tint = Some(([g.color.r() as f32 / 255.0, g.color.g() as f32 / 255.0, g.color.b() as f32 / 255.0], 0.18));
            }
            out.push(o);
        }
        out
    }

    /// Ghosts' names over their heads, the countdown, and the wait before the start.
    pub fn overlay(&self, ctx: &egui::Context, frame: &RenderFrame, view_proj: glam::Mat4) {
        let screen = ctx.content_rect();
        let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("round")));
        let place = match (&frame.round, &frame.game) {
            (Some(v), _) => v.place,
            (None, Some(g)) => g.place.code(),
            (None, None) => 0,
        };
        for g in self.ghosts.values().filter(|g| g.seen && g.place == place) {
            // (A car's roof is higher than a hero's head.)
            let lift = if g.kind.is_empty() || g.kind == "hero" { 1.4 } else { 2.2 };
            let head = view_proj.project_point3(g.pos + Vec3::Y * lift);
            if head.z < 0.0 || head.z > 1.0 || head.x.abs() > 1.2 || head.y.abs() > 1.2 {
                continue;
            }
            let at = egui::pos2((head.x * 0.5 + 0.5) * screen.width(), (0.5 - head.y * 0.5) * screen.height());
            let name = if g.name.is_empty() { "?".to_string() } else { g.name.clone() };
            p.text(
                at + egui::vec2(1.0, 1.0),
                egui::Align2::CENTER_BOTTOM,
                &name,
                egui::FontId::proportional(14.0),
                egui::Color32::from_black_alpha(200),
            );
            p.text(at, egui::Align2::CENTER_BOTTOM, &name, egui::FontId::proportional(14.0), g.color);
        }
        // A shared world: the other players' names over their heroes.
        if let (Some(g), Some(info)) = (&frame.game, &self.info) {
            for (seat, id) in g.heroes.iter().filter(|(s, _)| Some(*s) != info.playing().then_some(info.me)) {
                let Some(a) = g.actors.iter().find(|a| a.id == *id) else { continue };
                let head = view_proj.project_point3(a.feet + Vec3::Y * (a.height + 0.4));
                if head.z < 0.0 || head.z > 1.0 || head.x.abs() > 1.2 || head.y.abs() > 1.2 {
                    continue;
                }
                let at = egui::pos2((head.x * 0.5 + 0.5) * screen.width(), (0.5 - head.y * 0.5) * screen.height());
                let name = info.name(*seat);
                p.text(
                    at + egui::vec2(1.0, 1.0),
                    egui::Align2::CENTER_BOTTOM,
                    &name,
                    egui::FontId::proportional(14.0),
                    egui::Color32::from_black_alpha(200),
                );
                p.text(at, egui::Align2::CENTER_BOTTOM, &name, egui::FontId::proportional(14.0), info.color(*seat));
            }
        }
        let center = screen.center();
        match self.phase {
            Phase::Joining | Phase::Waiting => {
                p.text(
                    center + egui::vec2(0.0, screen.height() * 0.25),
                    egui::Align2::CENTER_CENTER,
                    pav_core::t!("session.waiting"),
                    egui::FontId::proportional(22.0),
                    egui::Color32::from_rgb(240, 198, 112),
                );
            }
            Phase::Countdown => {
                let left = (-self.hub_time / 1000.0).ceil().max(1.0) as i64;
                p.text(
                    center,
                    egui::Align2::CENTER_CENTER,
                    pav_core::lines::format_int(&pav_core::lines::language(), left),
                    egui::FontId::proportional(96.0),
                    egui::Color32::from_rgb(240, 198, 112),
                );
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ghost(place: u32) -> Ghost {
        Ghost {
            name: "B".into(),
            color: egui::Color32::from_rgb(90, 160, 255),
            def: None,
            feet_offset: 0.9,
            place,
            kind: "hero".into(),
            rot: Quat::IDENTITY,
            target_rot: Quat::IDENTITY,
            pos: Vec3::new(2.0, 0.0, 2.0),
            target: Vec3::new(2.0, 0.0, 2.0),
            state: PuppetState::default(),
            phase_rate: 0.0,
            heard_at: 0.0,
            seen: true,
        }
    }

    /// A hook game's ghost of a player on foot copies this player's hero, its look. While this
    /// hero is out of the frame (riding in a car, it isn't drawn) the ghost still shows, from the
    /// look's last template; a round that never saw the look draws none.
    #[test]
    fn a_hook_games_ghost_on_foot_shows_while_this_hero_is_out_of_the_frame() {
        let mut sim = pav_core::Sim::new("starter/round/ghost/0", 1).expect("the starter's round");
        sim.step(&pav_core::InputFrame::default());
        let frame = sim.frame();
        let view = frame.round.clone().expect("a hook game's round reports its standing");
        let hero = view.looks.iter().find(|(k, _)| k == "hero").map(|(_, e)| *e).expect("a hero look");
        assert!(frame.objects.iter().any(|o| o.id == hero), "the hero is drawn");
        let mut riding = frame.clone();
        riding.objects.retain(|o| o.id != hero);

        let mut r = Round::new();
        r.hook = Some("starter");
        r.ghosts.insert(1, ghost(view.place));
        let shown = r.ghost_objects(&frame);
        assert_eq!(shown.len(), 1, "the ghost shows");
        assert_eq!(shown[0].pos, Vec3::new(2.0, 0.0, 2.0), "where the other player is");
        assert_eq!(r.ghost_objects(&riding).len(), 1, "and still shows while this hero is out of the frame");

        let mut fresh = Round::new();
        fresh.hook = Some("starter");
        fresh.ghosts.insert(1, ghost(view.place));
        assert!(fresh.ghost_objects(&riding).is_empty(), "no look seen yet: nothing to copy");
    }
}
