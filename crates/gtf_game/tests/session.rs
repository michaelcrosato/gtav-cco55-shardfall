//! 52in1 sessions (crates/gtf_game/src/session.rs): a parallel round's start, score and stats,
//! and the moments' fairness (UPDATE_PLAN.md A8): the bot clears each inside its time on seeds
//! 1–5 (`GTF_SEEDS`, 3 by default here), doing nothing fails it, and the page lists exactly the
//! game's moments.

use gtf_game::Freeway;
use gtf_game::session::MOMENTS;
use pav_core::games::{Outcome, RoundScene};
use pav_core::{InputFrame, Sim};

fn sim(scene: &str, seed: u64) -> Sim {
    gtf_game::register();
    Sim::new(scene, seed).unwrap_or_else(|e| panic!("{scene}: {e:#}"))
}

fn game(sim: &Sim) -> &Freeway {
    sim.play().unwrap().get::<Freeway>().unwrap()
}

fn game_mut(sim: &mut Sim) -> &mut Freeway {
    sim.state.play.as_mut().unwrap().get_mut::<Freeway>().unwrap()
}

fn seeds() -> u64 {
    std::env::var("GTF_SEEDS").ok().and_then(|s| s.parse().ok()).unwrap_or(3)
}

#[test]
fn the_page_lists_the_games_moments() {
    let hub: serde_json::Value =
        serde_json::from_str(include_str!("../../../content/freeway/hub.json")).expect("hub.json is JSON");
    let listed: Vec<String> = hub["moments"].as_array().unwrap().iter().map(|m| m.as_str().unwrap().to_string()).collect();
    let ours: Vec<String> = MOMENTS.iter().map(|m| format!("{} {} {} {}", m.id, m.verb, m.seconds, m.goal)).collect();
    assert_eq!(listed, ours, "content/freeway/hub.json's moments are session::MOMENTS, in order");
    assert!(MOMENTS.len() >= 5, "a new submission needs five moments");
    let verbs: std::collections::BTreeSet<&str> = MOMENTS.iter().map(|m| m.verb).collect();
    assert!(verbs.len() >= 4, "four or more verbs: {verbs:?}");
}

#[test]
fn a_parallel_round_starts_in_a_car_and_scores_the_cash_it_earns() {
    let mut s = sim("freeway/round/parallel/1", 7);
    let v = s.play_round().expect("a round reports its standing");
    assert_eq!(v.score, 0.0);
    assert_eq!(v.stats.len(), 6);
    let g = game(&s);
    assert_eq!(g.crew.current, 1, "seat 1 plays Mack");
    assert_eq!(g.money, 0, "empty pockets: the HUD's cash is the score");
    assert!(!g.crew.unlocked, "the seat's crook for the whole round");
    let session = g.session.as_ref().unwrap();
    assert!(matches!(session.scene(), Some(RoundScene::Round { seat: 1, .. })));
    let car = session.start_car.expect("a car beside the player");
    assert!(s.state.entities.get(car).is_some());
    // The round offers the activities that pay (hold-ups, the race), not the story.
    let jobs: Vec<String> = g.open_missions().into_iter().map(|(k, _)| k).collect();
    assert!(jobs.len() >= 3 && jobs.iter().all(|k| k.starts_with("act_")), "a round's jobs: {jobs:?}");
    // Cash in: the score follows it.
    s.step(&InputFrame { cmds: vec!["cash 750".into()], ..Default::default() });
    let v = s.play_round().unwrap();
    assert_eq!(v.score, 750.0);
    assert_eq!(v.label, "$750");
    // The same seed starts every copy in the same place.
    let a = sim("freeway/round/ghost/0", 7);
    let b = sim("freeway/round/ghost/3", 7);
    let (pa, pb) = (a.feet(a.state.player.unwrap()).unwrap(), b.feet(b.state.player.unwrap()).unwrap());
    assert!(pa.distance(pb) < 0.5, "same start: {pa} {pb}");
}

/// A contact's call starts their mission in free roam, but in a cash round the phone starts no
/// story mission: Mack's Repo Man is Dez's, and switching Roxy to Dez would count his wallet as
/// cash earned.
#[test]
fn a_cash_rounds_phone_starts_no_story_mission() {
    use pav_core::input::{PadState, pad};
    for (scene, starts) in [("freeway/roam", true), ("freeway/round/parallel/2", false)] {
        let mut s = sim(scene, 7);
        s.step(&InputFrame::default());
        let (crook, money) = (game(&s).crew.current, game(&s).money);
        let mack =
            game(&s).contacts().iter().position(|(k, _)| k == "mack").unwrap_or_else(|| panic!("{scene}: Mack in Contacts"));
        let g = game_mut(&mut s);
        g.phone.open = true;
        g.phone.app = "contacts".into();
        g.phone.focus = mack;
        let call = PadState { held: pad::SOUTH, pressed: pad::SOUTH, ..Default::default() };
        s.step(&InputFrame { pad: call, ..Default::default() });
        s.step(&InputFrame::default());
        let g = game(&s);
        assert_eq!(g.missions.run.is_some(), starts, "{scene}: calling Mack starts Repo Man: {starts}");
        if !starts {
            assert_eq!(g.crew.current, crook, "{scene}: the seat's crook still plays");
            assert_eq!(g.money, money, "{scene}: no wallet comes in");
            assert_eq!(s.play_round().unwrap().score, 0.0, "{scene}: nothing earned");
        }
    }
}

/// The bot plays moment `id` on `seed`: the outcome and the seconds it took.
fn play(id: &str, seed: u64, bot: bool) -> (Option<bool>, f32) {
    let m = gtf_game::session::moment(id).unwrap();
    let mut s = sim(&format!("freeway/moment/{id}"), seed);
    for t in 0..m.seconds as u64 * 60 {
        let input = if bot { s.bot_input() } else { InputFrame::default() };
        s.step(&input);
        if let Some(o) = s.play_round().unwrap().outcome {
            return (Some(o), t as f32 / 60.0);
        }
    }
    (None, m.seconds as f32)
}

#[test]
fn every_moment_is_cleared_by_the_bot_in_its_time_and_failed_by_doing_nothing() {
    let mut problems = Vec::new();
    for m in MOMENTS {
        for seed in 1..=seeds() {
            let (won, secs) = play(m.id, seed, true);
            eprintln!("{} seed {seed}: bot {won:?} at {secs:.1} s of {}", m.id, m.seconds);
            if won != Some(true) {
                problems.push(format!("{} seed {seed}: the bot did not clear it in {} s ({won:?})", m.id, m.seconds));
            }
            let (idle, _) = play(m.id, seed, false);
            if idle == Some(true) {
                problems.push(format!("{} seed {seed}: doing nothing cleared it", m.id));
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    assert!(Sim::new("freeway/moment/nope", 1).is_err(), "an unknown moment is an error");
    let _ = Outcome::Playing;
}
