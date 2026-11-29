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
Upstream absorbed none of our engine patches. Instead it built parallel versions of several of
our extensions: a UI crate with a `ui` tool and UI in captures, drawn prompts, DualSense naming,
a quality cut for software GPUs, wall-clock frame time and the same wasm clippy fixes. For a hook
game like ours (one that draws through `present`, with `legacy_controls() == false`), each
feature is marked by what the game does with it:
- **guard**: it would misfire on a hook game; add a `!hook` guard or a config switch.
- **opt in**: worth having; taken up in U2–U4.
- **automatic**: arrives with the merge.
- **not available**: Shardfall-only.
- **follow** or **docs**: a rule to keep, or a document to update.

| Feature (commits) | For this game | The API, and what to watch |
|---|---|---|
| `pav_ui`, the `ui` tool, UI in captures (#77) | **guard** | Only for `Game::hud()` lines. Our two debug `hud()` lines make `has_ui()` true, so upstream's overlay would draw them on every capture. `has_ui()` must be false whenever `frame.present` is set |
| Languages: `t!`, plural forms, number formats, right to left, Noto fonts (#85, `docs/LANGUAGES.md`) | **opt in, with an engine change** | `pav_core::lines` (`t!`, `t_rich!`, `set_source`, `set_translations`, `choose`, `rtl`), the `game-lines`/`game-translations`/`font-NAME` blocks, `?lang=`. `pav_app::lang::init` hard-codes Shardfall's line book; a hook game needs to pass its own (e.g. `AppConfig::lines`). The fonts add about 6.4 MB to native binaries and about 5 MB to a page |
| The Pavilion plaza as the opening (#86–#88) | **guard** | `pav_core::plaza`, `Settings.splash`. Must come from `AppConfig` (a `plaza_start` field: Shardfall true, this game false), not be hard-coded |
| Drawn prompts and glyphs (#90, #93) | opt in, optional | `Game::prompts` → `HudFrame::prompts`, `pav_ui::glyph`, `pav_ui::controls`. We already have `UiModel::prompts` |
| Pad menus, TV scale (#99, #101–#104) | engine windows only | `pav_ui::padnav`, `menu.rs` (the new pause menu). The TV zoom applies to egui every frame; our kit sizes from its own rect and is unaffected |
| DualSense effects: light bar, triggers, touchpad, motion, speaker (#90, #97) | **guard**, then write our own | `pad_fx.rs`, `motion.rs` are driven by Shardfall's frame. A hook game would get only a gear-shift rumble: suppress it, since we use `AppRequests::vibrate` |
| Any pad in the browser (#94, #95) | automatic | `web/index.html` remaps non-standard and hat-switch pads |
| Same-screen co-op (#91), shout (#98–#100) | not available | Both need Shardfall's `arpg`. Watch one side effect: the primary pad becomes the first pad not taken by couch co-op |
| The hub (#89, #97, #102) | **opt in, with an engine change** | `pav_app::hub` is a generic bridge. `pav_app::round` is Shardfall's (E15, §6 U4) |
| The game hook | automatic | One addition: `fn prompts(&self, &Sim) -> Vec<(&'static str, String)>`, empty by default |
| `MAKE_A_GAME.md` → *Controls: controller first* | **follow** | Never bind PS or Create + Options. Upstream's input drops Create + Options taps; mask our `PadState` the same way |
| Cameras (#83, #84); patched copies' materials (#76) | automatic | Engine fixes |
| Vercel retired: one-file builds (#80–#82) | docs | Our build is already one file; drop PLAN.md's "optional Vercel" lines |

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
**First, before merging: rename our UI kit.**
- **Ours (E5)** is a game-agnostic kit that draws `present::UiModel`.
- **Upstream's** is Shardfall's egui UI plus the engine's UI services (`controls`, `glyph`,
  `padnav`, `fonts`, `headless`, `plaza`, `splash`, `tools`, `drive`). About ten `pav_app` modules
  and `pav_tools` use it, and it changed in 15 commits this month.
- **Decision:** keep upstream's as `pav_ui`. Rename ours to `crates/pav_kit` in one `engine:`
  commit (about ten paths plus docs). The add/add conflict and the duplicate workspace key
  disappear with it.
- **Later:** unify the two glyph renderers and the two device models.
- **Fonts:** build upstream's Noto set and our Anton and Barlow into one `FontDefinitions`,
  installed once. Upstream's `lang::install_fonts` replaces egui's fonts on each language switch,
  which would cost our kit a frame of fallback fonts.

| Conflict | Decision |
|---|---|
| `.gitignore`, `pav_core/src/lib.rs`, `pav_tools/Cargo.toml` | Both sides appended: keep both |
| `Cargo.lock` | Regenerate offline after the rename |
| `asset_watch.rs`, `animation_tools.rs`, `asset_tools.rs` | The same wasm clippy fix written two ways: take upstream's |
| `creature_tools.rs` | Take upstream's, and revert our auto-merged rename of `file_lock` (otherwise E0425) |
| `games/mod.rs` | Keep ours (`play_vehicles`, `time_scale`, `world_paused`, `legacy_controls`, `present`) plus their `prompts` |
| `vehicle.rs` | **Keep ours (vehicles v2) whole.** Upstream's torque gearbox changes the pull in each gear and would retune every car in the game. Port its `drive_hud` to our state: gear from `v.state.gear`, rpm as `(rpm - 0.3) / 0.7`. Drop or rewrite its four gearbox tests in `pav_core/tests/vehicles.rs` |
| `pav_view/src/build.rs` | Both added cut conditions: combine them (their plaza and `keep_below`, our `front_cut`) |
| `settings.rs` | Keep every field. The default scene and the plaza start come from `AppConfig` (`plaza_start`: Shardfall true, this game false) |
| `main.rs` | Keep our thin `main_with`. Their module list moves into our `pav_app/src/lib.rs`: drop `arpg_items`, `arpg_tree`, `arpg_ui` and `touch` (now in `pav_ui`); add `coop couch hub lang menu motion pad_fx round voice` |
| `input.rs` | Take upstream's structure (`PadButton`, `read_state`, extra pads, the `pad=N` scripts). Re-apply ours on top: `pad_bit` into `pav_core::input::pad` (touchpad included), the device family for the primary pad, the full `pad.state` block (held, pressed, sticks, analog L2 and R2), and the `l2=`/`r2=` script keys |
| `app.rs` (17 hunks) | Keep the union. A hook game skips Shardfall's per-frame pieces: add `&& !hook` guards to `guide_panel`, `game_lines`, `drive::gear` and `hint_bar`; no `pad_fx` gear; clear the pad taps. Use `pav_ui::game_lines`. Our sound-bank gains multiply their `effects`. Keep our software-GPU `trim` and scaler, plus their round clamp, `max_reach` and ghosts. Run `lang::init` and the fonts first, then our kit's |
| `session.rs`, `tools.rs` | Keep `pav_kit::Offscreen`, `render_timed` (our `perf`) and `render_hud` beside their `render_ui`/`read_ui`. Make `has_ui()` false whenever `frame.present` is set. Keep **one** `ui` tool: theirs plus `focus`, with a `PlayFrame` giving our model's JSON. Make `capture ui=` the flag, with `hud=` kept as an alias (our scripts and docs use it). Take the shorter help text |
| `pav_tools/tests/asset_errors.rs` | Merge the comment. The 48,000-character tool budget will likely fail (we were at 47,926): trim help text |
| `build-web.sh` | Take the union of options (`--package/--bin/--header` and `--hub/--session-mode/--model/--effort`). Run the line book and `--fonts` only when asked, not for every page. `pack_single_html.py` always stamps Shardfall's emblem: add `--icon` |
| `MAKE_A_GAME.md` | Keep ours with their Controls section and `prompts` line, plus one line for present games (`InputFrame.pad`, `UiModel::prompts`). Trim it under `docs_limits`' 16 KiB (the merge comes to about 16.5 KB) |
| `docs/REFERENCE.md`, `rooms/drift.toml` | Keep ours (the vehicles v2 text) |

**Fallout outside the conflict hunks**, to fix in the merge:
1. The root `Cargo.toml` declares `pav_ui` twice. The rename removes this.
2. `render_to_rgba_with` is defined twice in `pav_render/src/capture.rs`: keep ours, and build
   upstream's `headless::Overlay` with our `OVERLAY_FORMAT` (otherwise wgpu raises a format
   mismatch).
3. `pav_app/src/lib.rs` still declares the four modules upstream moved away.
4. `zones::Label.lean` is missing in seven `pav_world` literals; our `Decor.glow` is missing in
   upstream's `world.rs` and `plaza.rs`.
5. `Surfaces.asset` was renamed to `owner` (#76): fix `pav_view/src/assets.rs`.
6. Our `InputFrame` isn't `Copy`: add `.clone()` four times in upstream's `coop.rs`.
7. Signatures changed: `poll_gamepad(&PadExtra)`; `hint_bar`/`guide_panel` take prompts and a
   `PadStyle`; `Quality::name()` returns a `String`.
8. Upstream's per-frame code (TV zoom, splash, `pad_fx`, couch co-op) now runs for hook games
   too. A missing `!hook` guard shows up as an overdrawn or doubled HUD, which the U0 capture
   comparison catches.

Tests most at risk:
- `pav_tools`: `asset_errors`, `docs_limits`, `ui_hud`, `game_ui`, `e7_city`.
- `pav_core`: `vehicles`, `vehicles_v2`, `coop`, `moments`, `lines`.
- `pav_app`: the input and quality unit tests.
- `gtf_game`: `driving`, `replay`, `save`, `ui`, `frontend`.

### 4.3 Procedure
1. **A reproducible vendor update.** A new `scripts/vendor-update.sh COMMIT` (`build:`) makes the
   upstream-update commit on the last vendored base exactly as the trial did, on a branch
   `vendor/shardfall-SHORTSHA`, and records the new pin in `docs/ENGINE_UPSTREAM.md`. The first
   base is `689142b`; after this update, the vendor branch's head is the base, so the next update
   is again a clean three-way merge. Check the replay against upstream (`git diff --stat` matches
   upstream's own).
2. **Rename our UI kit first** (`pav_ui` → `pav_kit`, one `engine:` commit, its crates built and
   tested), so the merge has no add/add conflict.
3. **One merge, resolved in this order** (§4.2):
   1. The mechanical files, `main.rs` → `lib.rs`, `settings.rs` with `plaza_start`, `vehicle.rs`,
      `capture.rs` and the literal fixes. Then `cargo check`, and test `pav_core`, `pav_world`
      and `pav_view`.
   2. `input.rs`, `app.rs`, `session.rs` and `tools.rs`. Then check `pav_app` and `pav_tools`, and
      test `pav_tools`, trimming help text.
   3. `build-web.sh`, the packer and `MAKE_A_GAME.md`. Regenerate `Cargo.lock`.

   Commit the merge as `engine: merge upstream shardfall SHORTSHA`. Later fixes are separate
   `engine:` and `game:` commits.
4. **Build and test by layers**: `pav_core`, `pav_world`, `pav_ui`, `pav_kit`, `pav_view`,
   `pav_render`, `pav_audio`, `pav_app`, `pav_tools`, then `gtf_game` and `gtf_app`. Go crate by
   crate: test binaries are about 120 MB each.
5. **The gates** (§4.4), against the baseline taken in U0.
6. **Docs**: `docs/ENGINE_UPSTREAM.md` (the new pin), `docs/gtf/ENGINE_ANALYSIS.md` (what the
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
  (traffic, peds, roam, attract); `tests/replay.rs`; the PLAN.md §5.9 screens captured with
  the HUD and compared with U0's, pair by pair, looked at.
- The builds: `scripts/build-gtf-web.sh` (and `web-check.mjs`, desktop and phone flows);
  `scripts/build-windows.sh` and `scripts/smoke-windows.sh` under Wine.

### 4.5 Offering our patches upstream
Upstream's `FEEDBACK.md` still lists as waiting several things our extensions already do: stock
HUD widgets, a data-driven sound bank, per-scene cameras and top-down map data. In U6, list these
as an offer, best first, re-cut on upstream's current code:
1. **E1** (`AppConfig`/`main_with`, `games::register`, `cli::main_with`). It lifts upstream's own
   limit that a game must compile into the engine crate.
2. The catalogue fix (`aabc6ab`).
3. **E15**, the hub round for hook games (U4).
4. `Gfx::software`, with Auto → Low quality on a software GPU and the `?perf=1` line.
5. The gamma-correct capture overlay (`OVERLAY_FORMAT`).
6. The E8 sound bank.
7. The E7 renderer work. The unapplied `docs/gtf/patches/cloud_through.patch` still applies to the
   merged shader.
8. Puppet hair and headwear.
9. E2–E5 as a proposal.

Not offered: vehicles v2, `pav_world` and E13, which are too specific to this game.

Sending the offer (a PR or patches to `michaelcrosato/shardfall`) is the owner's call
(PLAN.md §10.6). The run only writes it up.

## 5. Part B: 52in1's standards

### 5.1 What a game needs today
The hub's own specifications, read at the run's start from the 52in1 checkout (they change: the
moments' minimum rose from three to five in November): `lib/hub/README.md` (Session Protocol v1,
client 1.4.0), `catalogue.md` (Catalogue v1), `languages.md` (Languages v1) and `retrofit*.md`
(how an existing game is brought up to them). The checker is `lib/hub/catalogue-check.mjs`; the
session checker is `scripts/hub-check.mjs`. A census of the wall at `37e2d82` shows what
"expected" means in practice. Of the 254 games added since 2026-11-20:
- 253 carry the full head, client 1.4.0, both language blocks and `hub:multiplayer`;
- 251 have moments;
- 244–248 carry the settings and DualSense tags.

**Levels:**
- **Required:** the checker or `hub-check` fails without it.
- **Expected:** every recent game has it; the checker only warns.

| What | Level | This game today |
|---|---|---|
| One file within 25 MiB (a folder: 95 MiB and 100 files) | Required | 14.2 MB ✓ (watch it: §5.2's size budget) |
| `<meta charset="utf-8">` within the first 1,024 bytes | Required | ✗ at byte 1,958: the Source Information comment comes first |
| The head in order. First the doctype, `<html lang>`, charset, viewport and `<title>` (`NAME — TAGLINE`, at most 40 + 60 characters). Then the description (≤200), theme colour, icon, `hub:catalogue` 1, `hub:type`, `hub:genre`, `hub:tags` (2–5 from the lists), `hub:controls` (≤160), `hub:model`, `hub:effort`, `hub:harness` and `hub:session`. Then, where they apply, `hub:source`, `hub:series`, `hub:players`, `hub:multiplayer`, `hub:webgpu`, `hub:dualsense` and the `hub:moment` tags. Then the `game-lines` block. Every tag comes before any script or style except the session client | Required | ✗ no `hub:` tags at all |
| The icon is a `data:image/…` URI of at most 32 KB | Required | ✗ `data:,` |
| No unknown `hub:` tags (there is no `hub:engine`) | Required | ✓ |
| Consistent tags | Required | — |
| — `hub:session-players` is the union of the online modes' seats, and the session mode is one of them | | |
| — `hub:players` is the most seats of the modes other than parallel and moments | | |
| — the co-op, versus and race tags each need a mode that plays that way | | |
| At least five moments for a new submission | Required | ✗ none |
| Nothing loaded from other sites; no `ai-hub:` storage keys; no top-frame navigation; inline scripts parse | Required | ✓ (an offline single file) |
| `hub:source` and `hub:series` spelled as the wall spells them (`Grand Theft Auto V` or `Grand Theft Auto 5`; series `Grand Theft Auto`) | Required (the online check) | — |
| Three strips, each set one size: baseline JPEGs at 640 × 480 q58 or 1920 × 1440 q90, no two alike | Required (package) | ✗ none |
| The session client 1.4.0, exactly once, as the first script, its hash a released one | Required for sessions; expected | ✗ |
| `hub-check`'s session timings, played at 1 and 2 players (parallel, moments) and 2, 3 and 4 players (ghost), on 150 ± 50 ms with 5% loss | Required for sessions | ✗ |
| — hello within 11 s, `ready()` within 20 s with no key press, the start within 15 s | | |
| — results within 5 + 2 s of time-up (moments: 2 s); the whole run within 300 s | | |
| `hub-check`'s session behaviour | Required for sessions | ✗ |
| — `Math.random` seeded the same on every copy; parallel sends nothing; ghost messages within 16 KB and 20 a second | | |
| — no errors, dialogs or sockets | | |
| — alone, about 6.5 s after load, a screen that isn't blank | | |
| `game-lines` (the hub adds `game-translations` at import) | Expected (253 of 254 recent) | ✗ |
| The player's settings read from `AIHubSettings`; `hub:dualsense`; the `gamepad` tag | Expected (244–248 of 254 recent) | ✗ |
| `hub:multiplayer`, `hub:effort`, `hub:harness` | Expected; the checker warns | ✗ |
| The browser check: the game fills 1600 × 900, 2100 × 900 and 1200 × 900; `?lang=en-XA`, `zh-XC` and `ar-XB` show; no console errors | Required (*Checks*) | the size ✓; languages ✗ |

Today's page fails the checker with 10 errors.

**Rules on the wall that touch this game:**
- **Classic-game names stay out of the title and the description.** *Grand Theft Auto* belongs
  only in `hub:source` and `hub:series`. The owner's rule is about titles and link previews.
- **A WebGPU-only game is never in Ranked.** Game nights deal it only when every seat has a
  hardware adapter.
- **Effort.** Games built on the Shardfall engine by Claude Opus or Claude Sonnet *at medium
  effort* (or by Grok) are not kept on the wall at all (52in1's README; `pnpm test` checks). The
  build must run above medium, and its `hub:effort` must say how it ran.
- **The translation size.** The hub's translation pass holds back, for the owner, any game whose
  English passes 50,000 characters (with every language, such a page grows 8–80 MB). It also stops
  if a page would pass 25 MB. Each language adds about 2 KB per 1,000 characters of English.
- **The Source Information block** is my-game-matrix's convention: 2,381 pages carry it, but no
  hub code reads it. It stays, below the head's tags.

**The import is the owner's step.** A game from outside my-game-matrix comes in only on the
owner's word, in a 52in1 session:
1. `pnpm ingest PATH`. It writes `games/FILE`, `covers/SLUG/`, and `data/added.json`,
   `source-dates.json` and `import-registry.json`. `Grand-Theft-Freeway-BX.html` lands as slug
   `grand-theft-freeway-bx`; `-BX` isn't read as a version.
2. `node scripts/translate.mjs --games games/FILE`, then `--catalogue SLUG` (nine languages, at
   medium on Haiku or Sonnet).
3. `pnpm test`, a **New games:** line in `PATCH-NOTES.md`, and a push to `main`, which deploys.

A later build ships as `-v2` and onward: delete the old file and its covers, and carry the
`added` date, as Shardfall's v8 → v10 were done. Naming the engine on the wall is an
`engine` entry in 52in1's `data/overrides.json`, also the hub's side.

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
  haptics, touchpad`; `hub:session` 1 with its goal (≤60) and how-to (≤80, controls separated
  by `;`, which Shardfall's page gets wrong with `·`) and 6 minutes; one `hub:moment` per moment;
  the theme colour `#ff7a3d`; an SVG emblem as a `data:image/svg+xml` icon (≤32 KB; today's page
  has `data:,`); then the `game-lines` block. The Source Information comment moves below the
  head's tags so `<meta charset>` is within the first 1,024 bytes. `hub:effort` says how the
  build that ships actually ran, never medium (§5.1).
- **The round** (`AIHub.active`): no title, menus, attract, pause or quitting. The world is built
  from the round's seed (a seeded start in Paloma Bay, a car beside the player, the protagonist by
  seat: Dez, Mack, Roxy, Dez), `ready()` once the start is streamed in, held still until
  `time() >= 0`, the round's logic run apart from drawing (upstream's `App::tick_round`), `time-up`
  reported at once, `end` stops input and sound. `hub-check` wants `ready()` from every copy
  within 20 s with two to four copies on SwiftShader: the round's start must stream little (a
  start chosen near little geometry, the population filled after `ready()`), measured early.
- **Parallel and ghost: "Earn the most cash before time runs out"** (6 minutes). The score is the
  cash the round earned (what the game already pays: stunt jumps, hold-ups, races, vigilante,
  random events), the label `$4,250`; up to six stats the game already keeps (cash, stunt jumps,
  cars stolen, stars escaped, top speed, wasted). Ghost: each copy sends its player's look once
  and ten times a second where it is and its pose (on foot the puppet, in a car the car); the
  others are drawn as view objects with their seat's colour and name, never in this copy's world.
- **Moments: at least five, from nine candidates.** Each is a short mission, opened straight
  into, set up from `AIHub.rng(moment)` and reported once with `result({ won, time })`. The
  mission language already has the steps, a `[[fail]]` timer and a bot for every step. Keep every
  candidate that passes the fairness check below, and at least five. The helicopter landing may
  need a new bot behaviour; drop it before writing one if five others pass.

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
  languages `en-XA`, `zh-XC` and `ar-XB` over every PLAN.md §5.9 screen.
- **The size budget**: the page within 25 MiB after the hub has added every language.
  - The fonts take today's 14.2 MB to about 19 MB.
  - Each language adds about 2 KB per 1,000 characters of English, so the English line book
    should stay near **30,000 characters**: about 4.7 MB for 79 languages, and well under the
    hub's 50,000-character hold (Shardfall's book is about 35,000).
  - Measure the book in U3. If it runs long, the radio's long talk (SPNN's program, the DJs'
    banter) stays English flavour outside the book, as the signs do.
  - Try `wasm-opt -Oz` (binaryen) on the wasm as well; the pipeline doesn't run it yet.
- **Phones**: the game stays attract-only on touch (D9), so no `touch` tag; the hub offers it
  where there's a controller or keys.
- **Covers**: three big frames (1920 × 1440, JPEG quality 90, a 960 × 720 window at scale 2) from
  the finished page outside a session: `0.jpg` the title over the city, `1.jpg` a golden-hour
  drive on Route 404, `2.jpg` a three-star chase under the helicopter's searchlight. Each is
  under 3 MiB (the hub drops bigger frames) and looked at.
- **The package**: `target/hub/package/` with `games/Grand-Theft-Freeway-BX.html` (≤25 MiB,
  slug `grand-theft-freeway-bx`) and `covers/grand-theft-freeway-bx/0..2.jpg`; handed over, not
  committed. It passes:
  - `catalogue-check.mjs` (from the 52in1 checkout's `lib/hub/`);
  - the session harness (`harness.html` with `bridge.js` and `round.js`);
  - 52in1's own `scripts/hub-check.mjs`. It needs Playwright on `NODE_PATH`, serves only the 52in1
    checkout (put the page inside a scratch copy of it), runs one game at a time (1–3 GB a copy),
    and takes `--browser-args "--enable-unsafe-webgpu --enable-features=Vulkan
    --use-vulkan=swiftshader --use-webgpu-adapter=swiftshader --use-angle=swiftshader"`. In this
    cloud image, also set `CHROMIUM_KEEP_GL_SWITCHES=1` (session 6, `scripts/web-check.mjs`).

### 5.3 Not adopted, and why
- **52in1's own working rules** (work on `main`, a `PATCH-NOTES.md` line per change, pnpm, the
  Cloudflare deploy) govern the hub's repository, not a game's. This repository keeps its
  `CLAUDE.md`.
- **Shared-world co-op and versus, same-screen co-op, touch play, motion steering, the speaker
  and the microphone**: stretch goals (§6). The game's simulation is deterministic, so lockstep is
  possible, but a city with traffic and physics in lockstep is a project of its own.
- **The nightly import** takes games from my-game-matrix; this game comes in by `pnpm ingest`
  when the owner says so.
- **A `hub:engine` tag**: the checker refuses it. Naming Pavilion on the wall is an `engine`
  entry in 52in1's `data/overrides.json`, on the hub's side.
- **A matrix run record** (the build record that gives a game's details their tiles): Shardfall
  has none either. It's optional and can be added if the owner wants the tiles.
- **Ranked play**: a WebGPU-only game is never dealt there. The engine is WebGPU only by its
  doctrine (principle 6), so this stays.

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
  split=true`, the bots on seeds 1–5, the PLAN.md §5.9 captures with the HUD, the soaks' JSON.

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
- **The game**: session mode, parallel and ghost, at least five moments from the nine
  candidates, the player's settings, the DualSense's extras, the hub's controller rules (§5.2).
  Exit: A7–A9.

**U5 — The package and the hub's checks.** `content/freeway/hub.json`; the page and package
scripts (upstream's `build-hub.sh` and `hub-package.sh` generalized with `--package`, `--bin` and
`--hub`, as `build-web.sh` already takes them, or game-specific copies), the covers script, the
page within 25 MiB. The three checks: the checker (no ✗, every ! looked at), the session harness
(parallel, ghost and moments with 2 and 4 players, and `players=4&latency=150&jitter=50&loss=5`),
the browser (1600 × 900, 2100 × 900 and 1200 × 900 filled; the three test languages; no console
errors); 52in1's own `scripts/hub-check.mjs` on the page (§5.2, *The package*); and
`scripts/hub_session.mjs` real sessions with two players. Exit: A10.

**U6 — Docs and delivery.** `README.md` (building the page and the package), `docs/gtf/HUB.md`
(the game on 52in1, as upstream's `docs/AI_HUB.md` is for Shardfall), `docs/gtf/HANDOFF.md`
(E15 and the new extension map), `HANDOFF.md`, `PROGRESS.md` (A1–A12);
`dist/GrandTheftFreeway-BX.html` rebuilt and committed once with its Source Information header;
the package zipped and sent; the PR's description current; the final report. Exit: A11–A12.

**Stretch, not in A1–A12**: shared-world co-op and versus (lockstep through the hub, upstream's
`pav_app::coop` as the model), same-screen co-op (`pav_app::couch`), touch play, motion steering,
the speaker (the police scanner's chirps).

## 7. Acceptance
| Row | Done when |
|---|---|
| A1 Engine | the merge commit has the vendor branch as its second parent; `docs/ENGINE_UPSTREAM.md` names the new pin; every conflict resolved as §4.2 says (or the change recorded in Decisions) |
| A2 Checks | fmt, WGSL, workspace clippy and wasm clippy clean; every crate's tests pass, counts recorded |
| A3 Upstream's behaviour | the starter's bot wins 3/3; Shardfall's town, a descent level and the plaza captured and looked at |
| A4 The game unchanged | the bots win every story mission and activity on seeds 1–5; the evasion test; every perf view within budget and within 10% of U0; the soaks clean; replay exact; the PLAN.md §5.9 captures compared with U0's |
| A5 Builds | the browser page passes `web-check.mjs` (desktop and phone flows); the Windows build boots under Wine |
| A6 Languages | every player-facing line in the book; `en-XA` shows no plain English on any PLAN.md §5.9 screen; `zh-XC` no boxes or overflow; `ar-XB` mirrored; the page carries `game-lines` |
| A7 Sessions | the harness passes parallel and ghost with 2 and 4 players and the network-trouble case; `hub_session.mjs` with two players; outside a session the game behaves as before |
| A8 Moments | at least five tagged moments (from nine candidates) with four or more verbs; each cleared by the bot on seeds 1–5 inside its time and failed by doing nothing; the harness passes moments |
| A9 Settings and controller | music and effects follow `AIHubSettings` (measured with `audio_capture` or a test); every screen works on a pad; each extra in `hub:dualsense` exercised |
| A10 Package | the checker passes with no ✗ and every ! looked at; `hub-check.mjs` passes; the three browser checks pass; the page is within 25 MiB and the English line book near 30,000 characters (under the hub's 50,000 hold); the covers looked at |
| A11 Docs | `README.md`, `docs/gtf/HUB.md`, `HANDOFF.md`, `docs/gtf/ENGINE_ANALYSIS.md` and `PROGRESS.md` current; the upstream offer listed (§4.5) |
| A12 Delivery | the package and the rebuilt page sent; the PR current; the final report gives the `pnpm ingest` and `scripts/translate.mjs` commands for a 52in1 session |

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
- Play with friends: game nights in parallel, ghost and moments. Five to nine moments of 20–60
  seconds turn the game's best set pieces (stunt jumps, the chases, the helicopter, the heist's
  truck) into a party game, and moments are dealt to players who never chose the game.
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
| The page passes 25 MiB once the hub adds every language (fonts take it to about 19 MB) | the English line book near 30,000 characters; the radio's long talk outside it if needed; `wasm-opt -Oz`; measured in U3 and U5 |
| Upstream's per-frame code (TV zoom, splash, `pad_fx`, couch co-op) runs for hook games too | a `!hook` guard on each (§4.2); an overdrawn or doubled HUD shows in the U0 capture comparison |
| Shardfall-engine builds at medium effort are removed from the wall | run above medium (§10), and `hub:effort` states how the shipped build actually ran |
| A WebGPU-only game reaches fewer players (never in Ranked; game nights only when every seat has a hardware GPU) | accepted: the engine is WebGPU only (doctrine 6) |
| 52in1's standards move (the moments' minimum rose in November) | read `lib/hub/` at U0, record the commit, re-run the checker just before handing over |
| 52in1 is private; upstream's scripts fetch the checker from 52in1.com | attach 52in1 read-only and use its `lib/hub/`; propose the host only if a script needs it |
| Publishing to the wall | the run hands the package over; `pnpm ingest` and the deploy are the owner's (PLAN.md §10.6) |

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
- **The wall itself has a floor.** 52in1 removes Shardfall-engine games built by Claude at
  medium effort, and the page's `hub:effort` must say how the build that ships was made.

Keep one level for the whole run, so `hub:effort` is simply `max`. If cost forces a cut, `high`
is the floor: never `medium` or below, and then `hub:effort` must name the lowest level the
shipped code was written at. Subagents doing read-only reviews may run lower, since they write
nothing that ships.

**Model:** the most capable model available to the session, as for M0–M10. Its maker's name goes
only into the page's `hub:model`, given on the build's command line, never into the repository.

**Time:** about 45–65 hours of agent work, so expect several sessions; the `/goal` resumes from
`PROGRESS.md`.

| U0 | U1 | U2 | U3 | U4 | U5 | U6 |
|---|---|---|---|---|---|---|
| 1 h | 18–22 h (of which about 4 h is verification) | 2–4 h | 6–10 h | 12–18 h | 4–6 h | 1–2 h |

Builds on 4 vCPUs are a large share of U1.

## 11. The `/goal`
This plan lives on branch `claude/upbeat-ramanujan-w80k8n` (draft PR #3) until that PR is
merged. Either merge it first, or start the session on that branch.

Start a session on the `gtav-cco55-shardfall` cloud environment and run `/effort max` (§10).
Then send the block below: 3,009 characters, under the 4,000 limit.

```
/goal Execute UPDATE_PLAN.md to completion on this branch: update the vendored Pavilion engine to upstream michaelcrosato/shardfall main (d199a74 at planning) and bring Grand Theft Freeway-BX to 52in1's current standards, ending with a hub package that passes the hub's checks.
Read CLAUDE.md, HANDOFF.md, PROGRESS.md (Now) and UPDATE_PLAN.md whole; PLAN.md stays the game's source of truth. Attach michaelcrosato/52in1 read-only with add_repo, clone it shallow, read its lib/hub/ (README.md, catalogue.md, languages.md, retrofit*.md) and record the commit read in PROGRESS.md. If a host is refused, propose it with update_environment.
Work U0 to U6 in order; each ends green, pushed, with evidence in PROGRESS.md:
U0: baseline in out/u0 from a release gtf (perf view=all split=true, bots on seeds 1-5, the PLAN 5.9 captures with the HUD, soaks). If upstream main moved, redo the 4.1 trial merge on the new head and update 4.2.
U1: rename our UI kit pav_ui to pav_kit first (one engine: commit); then scripts/vendor-update.sh and one three-way merge, resolved and fixed as 4.2 decides (vehicles v2 kept, !hook guards, one ui tool); pass every 4.4 gate against U0; new pin in docs/ENGINE_UPSTREAM.md.
U2: take up the upstream features section 3 marks for the game.
U3: languages: every player-facing line in content/freeway/lines.toml through t!, gtf lines, the page's game-lines block; en-XA, zh-XC and ar-XB clean on every screen; the English book near 30,000 characters (5.2 size budget).
U4: E15, the hub round for hook games (engine: commits free of game code, exercised by the starter game too); then the game's session mode, parallel and ghost scored by cash, at least five moments from the 5.2 candidates (each cleared by its bot on seeds 1-5 inside its time, failed by doing nothing), the player's settings and the DualSense extras; ready() within 20 s on SwiftShader.
U5: content/freeway/hub.json, the page and package scripts, three big covers you look at; catalogue-check clean; the harness passing parallel, ghost and moments with 2 and 4 players and the network-trouble case; 52in1's scripts/hub-check.mjs passing; hub_session.mjs with two players; the browser checks at the three window sizes; the page within 25 MiB.
U6: README, docs/gtf/HUB.md, HANDOFF.md, docs/gtf/ENGINE_ANALYSIS.md, the 4.5 upstream offer; rebuild and commit dist/GrandTheftFreeway-BX.html once.
Follow CLAUDE.md: engine:, game:, content:, docs:, build: commits; checks before every push; look at every capture; push often; keep the draft PR current; decisions in PROGRESS.md; escalate only PLAN 10.6 items. Never push to 52in1 or shardfall and never ingest: the owner does that. The page's hub:effort states the effort this run used.
Done = UPDATE_PLAN section 7's rows A1-A12 checked in PROGRESS.md with evidence from this run; the package (target/hub/package, zipped) and the rebuilt page sent to me; the final report says what changed, what remains, and the exact pnpm ingest and translate commands for a 52in1 session.
```
