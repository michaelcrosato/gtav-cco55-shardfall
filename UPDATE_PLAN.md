# UPDATE_PLAN — the engine to upstream, the game to 52in1's standards

Written 2026-11-28 (session 6) from a review of the engine's upstream, `michaelcrosato/shardfall`
at `d199a74` (2026-11-19), and of the hub, `michaelcrosato/52in1` at `37e2d82` (2026-11-28; its
specifications are in its `lib/hub/`), with a trial merge run while planning. `PLAN.md` stays the
game's source of truth (design, rules, D1–D16). This is the next phase: milestones U0–U6 (§6),
acceptance A1–A12 (§7), benefits (§8), risks (§9), the effort level (§10) and the `/goal` that
runs it (§11).

## 1. Goal
1. **The engine.** Bring the vendored Pavilion engine from the pin, `0098196` (2026-10-16,
   Shardfall #74), to upstream `main` (`d199a74` at planning; take whatever `main` is when the run
   starts) as a real three-way merge: every Grand Theft Freeway-BX engine extension kept, every
   upstream fix and feature in, and a merge base left for the next update.
2. **52in1.** Bring Grand Theft Freeway-BX to 52in1's current standards (AI Hub Catalogue v1,
   Session Protocol v1 with client 1.4.0, AI Hub Languages v1, the player's settings and the
   controller) and build a package that passes the hub's three checks, ready for the owner to put
   on the wall. Putting it there (`pnpm ingest` in 52in1, which deploys 52in1.com) is the owner's
   step, not this run's.
3. **Nothing lost.** Everything the game does today keeps working: D1–D16 stay true.

## 2. Where things stand (2026-11-28)
| | |
|---|---|
| Our engine | `0098196` vendored in `689142b` (M0); 24 `engine:` commits since: E1–E14 and the later ones (`docs/gtf/HANDOFF.md` → *Where the engine extensions live*) |
| Upstream | `d199a74` (#107): 34 commits since the pin; 154 files, +24,396 / −3,005 lines. Same toolchain (Rust 1.98.1) and dependency versions (wgpu 30, egui 0.36, glam 0.33, rapier 0.36); one new crate, `pav_ui` |
| Trial merge | 24 files conflict, every other upstream change applies cleanly (§4.1) |
| 52in1 | 3,234 games on the wall. Shardfall is there (`games/shardfall-v10.html`, 17.8 MB, three covers) through the engine's hub pipeline (`docs/AI_HUB.md` upstream). Grand Theft Freeway-BX is not |
| The game | M0–M10 done, D1–D16 checked; `dist/GrandTheftFreeway-BX.html` 14.2 MB; session 6's environment check (PR #3) |

## 3. What upstream did since the pin
<!-- U3-AGENT-FEATURES -->

## 4. Part A: the engine update

### 4.1 The trial merge (done while planning)
Upstream's change set (`git diff 0098196 d199a74`) was replayed on our vendoring commit `689142b`
the way `scripts/vendor-engine.sh` maps it (upstream `README.md` → `docs/ENGINE_README.md`,
`CLAUDE.md` → `docs/ENGINE_CLAUDE.md`, `pavilion-lite/` and our own files skipped, executable bits
kept: the replay equals upstream's 154 files exactly), then merged into our head `53aea6d`.
24 files conflict:

| File | Hunks | Lines in conflict | Why |
|---|---|---|---|
| `crates/pav_ui/src/lib.rs`, `Cargo.toml` | 1 + 1 | 544 + 22 | add/add: both sides created a `pav_ui` crate |
| `crates/pav_app/src/app.rs` | 17 | 385 | our hook-game shell (E13) against upstream's hub, couch, menus, languages |
| `crates/pav_core/src/vehicle.rs` | 5 | 273 | our vehicles v2 (E9) against upstream's gears and trigger throttle |
| `crates/pav_app/src/input.rs` | 9 | 270 | our `InputFrame` v2 (E2) against upstream's any-pad and DualSense input |
| `crates/pav_tools/src/session.rs` | 4 | 116 | our tools (E12) against upstream's `ui`, `lines`, moments |
| `crates/pav_app/src/main.rs` | 1 | 47 | start-up flags |
| `crates/pav_tools/src/tools.rs` | 8 | 42 | tool registry and help |
| `crates/pav_app/src/settings.rs` | 4 | 36 | settings fields |
| `crates/pav_core/src/games/mod.rs` | 1 | 30 | the game hook (E1/E3) |
| `scripts/build-web.sh`, `docs/MAKE_A_GAME.md` | 2 + 1 | 26 + 26 | our `--package/--bin` against upstream's `--hub/--lines/--fonts` |
| `crates/pav_view/src/build.rs` | 3 | 21 | view building (E6) |
| 12 small ones | 1–2 each | 4–18 | `animation_tools.rs`, `asset_tools.rs`, `rooms/drift.toml`, `pav_tools/tests/asset_errors.rs`, `Cargo.lock`, `docs/REFERENCE.md`, `.gitignore`, `creature_tools.rs`, `asset_watch.rs`, `pav_core/src/lib.rs`, `pav_tools/Cargo.toml` |

Beyond the textual conflicts: upstream deleted `pav_app/src/touch.rs` (it moved to
`pav_ui/src/touch.rs`). Ours is unchanged, so the deletion applies, but our `app.rs` still uses
`crate::touch` and won't compile until it follows the move.

### 4.2 Decisions for the conflicts
<!-- U3-AGENT-CONFLICTS -->

### 4.3 Procedure
1. **A reproducible vendor update.** A new `scripts/vendor-update.sh COMMIT` (`build:`) makes the
   upstream-update commit on the last vendored base exactly as the trial did, on a branch
   `vendor/shardfall-SHORTSHA`, and records the new pin in `docs/ENGINE_UPSTREAM.md`. The first
   base is `689142b`; after this update, the vendor branch's head is the base, so the next update
   is again a clean three-way merge. Check the replay against upstream (`git diff --stat` matches
   upstream's own).
2. **One merge, resolved in order** (§4.2): the workspace and `Cargo.lock`, `pav_ui`, `pav_core`
   (the game hook, `lib.rs`, `vehicle.rs`), `pav_app` (`input.rs`, `settings.rs`, `main.rs`,
   `app.rs`), `pav_tools`, `pav_view`, then scripts and docs. Commit the merge as
   `engine: merge upstream shardfall SHORTSHA`; later fixes are separate `engine:`/`game:` commits.
3. **Build and test by layers**: `pav_core`, `pav_world`, `pav_ui`, `pav_view`, `pav_render`,
   `pav_audio`, `pav_app`, `pav_tools`, then `gtf_game`, `gtf_app` (crate by crate: test binaries
   are ~120 MB each).
4. **The gates** (§4.4), against the baseline taken in U0.
5. **Docs**: `docs/ENGINE_UPSTREAM.md` (the new pin), `docs/gtf/ENGINE_ANALYSIS.md` (what the
   update brought), `docs/gtf/HANDOFF.md` (the extension map), `PROGRESS.md` (evidence).

### 4.4 The gates (each against U0's baseline)
- `cargo fmt --all --check`; `scripts/check-wgsl.sh`; `cargo clippy --workspace --all-targets --
  -D warnings`; `cargo clippy -p pav_app -p gtf_app --target wasm32-unknown-unknown -- -D warnings`.
- Every crate's tests, upstream's new suites included (`pav_core/tests/coop.rs`, `moments.rs`,
  `pav_tools/tests/game_ui.rs`, `docs_limits.rs`).
- Upstream's behaviour: `pav play scene=starter bot=true seeds=3` wins 3/3; Shardfall's town, a
  descent level and the Pavilion plaza captured and looked at.
- The game: every story mission and activity won by its bot on seeds 1–5
  (`GTF_SEEDS=5 cargo test --release -p gtf_game --test missions -- --ignored`); the 3★ evasion
  test; `gtf perf view=all split=true` within every budget and within 10% of U0; the soaks
  (traffic, peds, roam, attract); `tests/replay.rs`; the §5.9 screens captured with the HUD and
  compared with U0's, pair by pair, looked at.
- The builds: `scripts/build-gtf-web.sh` (and `web-check.mjs`, desktop and phone flows);
  `scripts/build-windows.sh` and `scripts/smoke-windows.sh` under Wine.

### 4.5 Offering our patches upstream
<!-- U3-AGENT-UPSTREAM -->

## 5. Part B: 52in1's standards

### 5.1 What a game needs today
The hub's own specifications, read at the run's start from the 52in1 checkout (they change: the
moments' minimum rose from three to five in November): `lib/hub/README.md` (Session Protocol v1,
client 1.4.0), `catalogue.md` (Catalogue v1), `languages.md` (Languages v1) and `retrofit*.md`
(how an existing game is brought up to them).
<!-- U3-AGENT-STANDARDS -->

### 5.2 The design for Grand Theft Freeway-BX on the wall
- **The page's head** (`content/freeway/hub.json`, written into the page by the packer):
  `Grand Theft Freeway-BX — Three crooks, one freeway, one perfect job`; the description (≤200
  characters): *An open-world crime caper in Paloma Bay: steal any car, outrun five stars of
  police, switch between three crooks and pull the Freeway Job.*; `hub:type` Game; `hub:genre`
  Action; `hub:tags` `open world, crime, vehicles, third-person, gamepad`; `hub:controls` (≤160,
  the Couch's keycaps) such as `WASD to move; mouse to look; F to enter or leave a car; W / S to
  drive; Space to jump or handbrake; click to fire; gamepad to play`; `hub:source` Grand Theft
  Auto V and `hub:series` Grand Theft Auto (spelled as the checker says the wall spells them);
  `hub:harness` Claude Code; `hub:model` and `hub:effort` from the build's command line (never
  written into the repository); `hub:webgpu` required; `hub:players` 1-4; `hub:multiplayer`
  `parallel 1-4, ghost 1-4, moments 1-4`; `hub:dualsense` `light bar, adaptive triggers,
  haptics, touchpad`; `hub:session` 1 with its goal, how-to and 6 minutes; one `hub:moment` per
  moment; the theme colour `#ff7a3d`; an SVG emblem (≤32 KB); then the `game-lines` block.
- **The round** (`AIHub.active`): no title, menus, attract, pause or quitting. The world is built
  from the round's seed (a seeded start in Paloma Bay, a car beside the player, the protagonist by
  seat: Dez, Mack, Roxy, Dez), `ready()` once the start is streamed in, held still until
  `time() >= 0`, the round's logic run apart from drawing (upstream's `App::tick_round`), `time-up`
  reported at once, `end` stops input and sound.
- **Parallel and ghost: "Earn the most cash before time runs out"** (6 minutes). The score is the
  cash the round earned (what the game already pays: stunt jumps, hold-ups, races, vigilante,
  random events), the label `$4,250`; up to six stats the game already keeps (cash, stunt jumps,
  cars stolen, stars escaped, top speed, wasted). Ghost: each copy sends its player's look once
  and ten times a second where it is and its pose (on foot the puppet, in a car the car); the
  others are drawn as view objects with their seat's colour and name, never in this copy's world.
- **Moments: at least five, here nine**, each a short mission (the mission language already has
  the steps, a `[[fail]]` timer and a bot for every step), opened straight into, set up from
  `AIHub.rng(moment)`, reported once with `result({ won, time })`:

  | ID | Verb | Seconds | Goal |
  |---|---|---|---|
  | `pier-ramp` | jump | 20 | Land the Pier Ramp stunt jump |
  | `freeway-gap` | jump | 25 | Clear the Freeway Gap in one piece |
  | `lose-the-cops` | escape | 45 | Lose your two wanted stars |
  | `pretzel-sprint` | race | 60 | Win the sprint through the Pretzel |
  | `armored-truck` | stop | 45 | Stop the armored truck before it gets away |
  | `repo-run` | park | 45 | Steal the marked car and park it at the lot |
  | `dock-shootout` | defeat | 45 | Take down the dock gang |
  | `chopper-landing` | land | 40 | Land the helicopter on the hospital roof |
  | `rooftop-shield` | climb | 40 | Climb to the Lost Shield on the garage roof |

  A moment is fair: the bot clears it on seeds 1–5 inside its time, and doing nothing fails it
  (an acceptance check, A8). Each is also a scene for the tools (`freeway/moment/ID`).
- **The player's settings** (`window.AIHubSettings`, through the page's bridge): the game's music
  (the radio and the score) times `music`, its effects and dialogue times `effects`, applied again
  on `change`; the hub applies its own master volume and scales rumble by `vibration`, so the game
  leaves both alone; the game's own volume settings keep working and multiply. Natively nothing
  changes.
- **The DualSense**, only through `AIHubSettings.dualsense`, never opening the device: the light
  bar in the protagonist's colour, red and blue with three stars or more; adaptive triggers with
  resistance on R2's throttle and L2's brake, a break on a gun's trigger on foot; the game's
  existing rumbles as haptics (crashes, landings, gunfire, explosions); the touchpad's press opens
  the map. No motion, speaker or microphone: the game has no use for them yet.
- **The controller**: the game is controller-first already; check every screen against the
  retrofit's rules (Cross acts, Circle goes back, Options pauses, a press acts once, the PS button
  and Create + Options left to the hub) and take upstream's "any pad in the browser".
- **Languages** (AI Hub Languages v1, upstream's `docs/LANGUAGES.md`): a line book,
  `content/freeway/lines.toml` (menus, HUD, prompts, phone, missions' objectives and dialogue,
  subtitles, DJ cards, help), plus lines made from the data (vehicles, weapons, districts,
  stations), every player-facing string through `t!`, `gtf lines` writing the page's
  `game-lines` block, the `game-translations` block read at start, upstream's Noto fonts for
  other scripts (Anton and Barlow first for Latin) and right-to-left layout. The 3D world's text
  (street and district signs, the PALOMA sign) stays as drawn: place names. The three test
  languages `en-XA`, `zh-XC` and `ar-XB` over every §5.9 screen.
- **Phones**: the game stays attract-only on touch (D9), so no `touch` tag; the hub offers it
  where there's a controller or keys.
- **Covers**: three big frames (1920 × 1440, JPEG quality 90, a 960 × 720 window at scale 2) from
  the finished page outside a session: `0.jpg` the title over the city, `1.jpg` a golden-hour
  drive on Route 404, `2.jpg` a three-star chase under the helicopter's searchlight. Each looked
  at.
- **The package**: `target/hub/package/` with `games/Grand-Theft-Freeway-BX.html` (≤25 MiB) and
  `covers/SLUG/0..2.jpg` (the checker prints the slug); handed over, not committed.

### 5.3 Not adopted, and why
- **52in1's own working rules** (work on `main`, a `PATCH-NOTES.md` line per change, pnpm, the
  Cloudflare deploy) govern the hub's repository, not a game's. This repository keeps its
  `CLAUDE.md`.
- **Shared-world co-op and versus, same-screen co-op, touch play, motion steering, the speaker
  and the microphone**: stretch goals (§6). The game's simulation is deterministic, so lockstep is
  possible, but a city with traffic and physics in lockstep is a project of its own.
- **The nightly import** takes games from my-game-matrix; this game comes in by `pnpm ingest`
  when the owner says so.

## 6. Milestones
Each ends green (the §4.4 checks that apply), pushed, with its evidence in `PROGRESS.md`.

**U0 — Prepare.**
- The environment: the `gtav-cco55-shardfall` cloud environment (its setup script installs the
  toolchain, mingw-w64, Wine, `xwd`, wasm-bindgen and the creature compiler before the session
  starts). Attach `michaelcrosato/52in1` read-only (`add_repo`; it is private) and clone it
  shallow: `lib/hub/` holds the specifications, the checker (`catalogue-check.mjs`) and the
  harness (`harness.html`, `bridge.js`, `round.js`). Record the 52in1 commit read.
- Upstream: if `main` has moved past `d199a74`, read the new commits and redo §4.1's trial on the
  new head; update §4.2 where the conflicts changed.
- The baseline in `out/u0/` from a release `gtf` built before the merge: `perf view=all
  split=true`, the bots on seeds 1–5, the §5.9 captures with the HUD, the soaks' JSON.

**U1 — The engine merge** (§4). `scripts/vendor-update.sh`, the vendor branch, the merge, the
conflicts resolved as §4.2 decides, the compile fixes, every §4.4 gate, the docs. Exit: A1–A5.

**U2 — The platform features the game takes up**: what §3 marks *opt in* for this game. Exit: the
U1 gates still pass, and each adopted piece is shown working (a capture or a test).

**U3 — Languages** (§5.2): the line book, `t!` everywhere, `gtf lines`, the `game-lines` block,
the translations block read at start, the fonts, right to left. Exit: A6.

**U4 — Sessions.**
- **E15, the hub round for hook games** (`engine:`, upstreamable). Upstream's `pav_app::hub` is
  generic (the bridge: `active`, `info`, `events`, `ready`, `time`, `send`, `progress`, `result`,
  `settings`), but `pav_app::round` is written for Shardfall (`pav_core::arpg::round`, `moments`,
  `SEAT_CHARACTERS`). Give the game hook a round of its own: build the round's world from the
  seed, the seat and the moment; the score and its label; the stats; the ghost's look and pose;
  the moments and their outcome. Shardfall's path becomes one implementation of it, the starter
  game a second, so the engine tests it without Grand Theft Freeway-BX.
- **The game**: session mode, parallel and ghost, the nine moments, the player's settings, the
  DualSense's extras, the hub's controller rules (§5.2). Exit: A7–A9.

**U5 — The package and the hub's checks.** `content/freeway/hub.json`; the page and package
scripts (upstream's `build-hub.sh` and `hub-package.sh` generalized with `--package`, `--bin` and
`--hub`, as `build-web.sh` already takes them, or game-specific copies), the covers script, the
page within 25 MiB. The three checks: the checker (no ✗, every ! looked at), the session harness
(parallel, ghost and moments with 2 and 4 players, and `players=4&latency=150&jitter=50&loss=5`),
the browser (1600 × 900, 2100 × 900 and 1200 × 900 filled; the three test languages; no console
errors); and `scripts/hub_session.mjs` real sessions with two players. Exit: A10.

**U6 — Docs and delivery.** `README.md` (building the page and the package), `docs/gtf/HUB.md`
(the game on 52in1, as upstream's `docs/AI_HUB.md` is for Shardfall), `docs/gtf/HANDOFF.md`
(E15 and the new extension map), `HANDOFF.md`, `PROGRESS.md` (A1–A12); `dist/GrandTheftFreeway-BX.html`
rebuilt and committed once with its Source Information header; the package zipped and sent; the
PR's description current; the final report. Exit: A11–A12.

**Stretch, not in A1–A12**: shared-world co-op and versus (lockstep through the hub, upstream's
`pav_app::coop` as the model), same-screen co-op (`pav_app::couch`), touch play, motion steering,
the speaker (the police scanner's chirps).

## 7. Acceptance
| Row | Done when |
|---|---|
| A1 Engine | the merge commit has the vendor branch as its second parent; `docs/ENGINE_UPSTREAM.md` names the new pin; every conflict resolved as §4.2 says (or the change recorded in Decisions) |
| A2 Checks | fmt, WGSL, workspace clippy and wasm clippy clean; every crate's tests pass, counts recorded |
| A3 Upstream's behaviour | the starter's bot wins 3/3; Shardfall's town, a descent level and the plaza captured and looked at |
| A4 The game unchanged | the bots win every story mission and activity on seeds 1–5; the evasion test; every perf view within budget and within 10% of U0; the soaks clean; replay exact; the §5.9 captures compared with U0's |
| A5 Builds | the browser page passes `web-check.mjs` (desktop and phone flows); the Windows build boots under Wine |
| A6 Languages | every player-facing line in the book; `en-XA` shows no plain English on any §5.9 screen; `zh-XC` no boxes or overflow; `ar-XB` mirrored; the page carries `game-lines` |
| A7 Sessions | the harness passes parallel and ghost with 2 and 4 players and the network-trouble case; `hub_session.mjs` with two players; outside a session the game behaves as before |
| A8 Moments | at least five tagged moments (nine planned) with four or more verbs; each cleared by the bot on seeds 1–5 inside its time and failed by doing nothing; the harness passes moments |
| A9 Settings and controller | music and effects follow `AIHubSettings` (measured with `audio_capture` or a test); every screen works on a pad; each extra in `hub:dualsense` exercised |
| A10 Package | the checker passes; the three browser checks pass; the page is within 25 MiB; the covers looked at |
| A11 Docs | `README.md`, `docs/gtf/HUB.md`, `HANDOFF.md`, `docs/gtf/ENGINE_ANALYSIS.md` and `PROGRESS.md` current; the upstream offer listed (§4.5) |
| A12 Delivery | the package and the rebuilt page sent; the PR current; the final report gives the `pnpm ingest` command for a 52in1 session |

## 8. Benefits
**The engine update**
- 34 commits of upstream fixes and features, and future updates made routine: the drift is 24
  conflicting files after six weeks and grows with every upstream week; after this merge there
  is a proper merge base and a script for the next one.
- Features this game wants, ready-made: the languages machinery (`t!`, plural forms, number
  formats, fonts for many scripts, right to left), the controller-first kit (pad navigation,
  drawn prompts, any pad in the browser, the DualSense through the hub), the hub's session
  bridge, the camera fixes, the `ui` tool and UI in captures (agents check screens without a
  display).
- One engine for the owner's two Pavilion games on the wall: a fix made for one reaches the
  other.
- Our extensions offered upstream (§4.5) make the engine stronger for every future game and
  shrink what this repository carries alone.

**52in1's standards**
- The game reaches 52in1.com's wall beside 3,234 games, with its cabinet, covers and entry, found
  through the Genre, Tags, Together and DualSense filters.
- Play with friends: game nights in parallel, ghost and moments. Nine moments of 20–60 seconds
  turn the game's best set pieces (stunt jumps, the chases, the helicopter, the heist's truck)
  into a party game, and moments are dealt to players who never chose the game.
- Every language the hub serves: once the line book exists, the hub translates the game as it
  comes in, and its translation pass takes it to all 80 languages.
- The player's own volumes and vibration, the DualSense's light bar, triggers and haptics, and the
  hub's controller rules: the game feels like the rest of the wall.
- The hub's checker and harness keep the game working as the hub changes, on a path Shardfall has
  already proven on the same engine.
- The line book also helps the game alone: every word in one place, ready for subtitles,
  accessibility and voice.

## 9. Risks and mitigations
| Risk | Mitigation |
|---|---|
| The two `pav_ui` crates collide | decided before merging (§4.2); the game's screens compared with U0's captures |
| A merge that compiles but plays differently | U0's baseline and U1's gates: bots on five seeds, perf, replay, captures pair by pair |
| Upstream moves during the run | take `main` at U0; later commits wait for the next update, which the vendor script makes routine |
| Rounds on the hub's test machines (SwiftShader at 0.5–1 s a frame; four copies on one machine must be ready within 20 s) | the round's logic runs apart from drawing (upstream's `tick_round`); low quality and a small render scale on a CPU adapter; measure four-copy `ready()` early in U4 |
| Moments that differ between copies | every set-up draw from `AIHub.rng(moment)`; a test sets each moment up twice from one seed and compares the world's hash |
| Text missed by the line book | `en-XA` on every screen, and a test that fails on player-facing literals outside the book |
| The page passes 25 MiB with the fonts | fonts packed as upstream packs them (compressed, decoded on demand); measured in U3 |
| 52in1's standards move (the moments' minimum rose in November) | read `lib/hub/` at U0, record the commit, re-run the checker just before handing over |
| 52in1 is private; upstream's scripts fetch the checker from 52in1.com | attach 52in1 read-only and use its `lib/hub/`; propose the host only if a script needs it |
| Publishing to the wall | the run hands the package over; `pnpm ingest` and the deploy are the owner's (PLAN §10.6) |

## 10. Effort level, model and time
**Recommended effort: `max`** (set it with `/effort max` before starting the `/goal`), for these
reasons:
- **The merge is core-engine surgery.** It touches 24 conflicting files in input, vehicles, the
  app shell and the UI. A subtle mistake shows up hours later, as a bot that stops winning or a
  screen that draws wrong, so careful reasoning at the moment of resolving pays for itself.
- **The sessions work fails in timing- and determinism-dependent ways.** Rounds, ghosts and
  moments run across up to four copies on slow software GPUs, which is where shallow reasoning
  costs the most reruns.
- **The run is long.** It's autonomous and many hours long, with dozens of verification loops,
  and judgment compounds over that span. The M0–M10 build ran at `max` and met all sixteen
  Definition of Done rows.

If cost matters, keep `max` for U1 and U4 and drop to `high` for U3's line extraction and U5's
packaging (`/effort high` between milestones), or hand those batches to subagents.

**Model:** the most capable model available to the session, as for M0–M10. Use subagents for
read-only reviews and mechanical batches.

**Time:** about 30–50 hours of agent work: U0 1 h, U1 6–10 h, U2 2–4 h, U3 6–10 h, U4 10–16 h,
U5 3–5 h, U6 1–2 h. Expect several sessions; the `/goal` resumes from `PROGRESS.md`.

## 11. The `/goal`
<!-- U3-GOAL -->
