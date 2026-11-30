# HANDOFF — Grand Theft Freeway-BX, end of the update run (2026-11-29; U0-U6 done)

For whoever picks this up next (a session after a compaction, a maintainer, an engine agent).
Read `CLAUDE.md` (it imports `docs/DOCTRINE.md`), then this page, then `PROGRESS.md` → "Now".
`PLAN.md` is the source of truth for scope and design; `UPDATE_PLAN.md` was this run's plan;
`PROGRESS.md` holds the evidence, the decisions and the open issues; `docs/gtf/HANDOFF.md` is the
map for growing the game and `docs/gtf/HUB.md` the game on 52in1.

## Where things stand
- **The engine is upstream Shardfall `d199a74`** (one three-way merge, `d74f25e`; the pin in
  `docs/ENGINE_UPSTREAM.md`), with our extensions on top: E1-E15, all `engine:` commits free of
  game code. E15 (this run) is the 52in1 round for hook games: a round is a scene and
  `Game::round` reports it (`docs/AI_HUB.md`, *Hook games*).
- **The game is ready for 52in1** (`docs/gtf/HUB.md`):
  - the page carries 52in1's head from `content/freeway/hub.json`, the session client 1.4.0,
    the line book (`game-lines`, 974 lines, about 30,300 characters, the radio's DJs and news
    anchor included) and the fonts;
  - parallel and ghost rounds ("earn the most cash before time runs out") and six moments;
  - the player's 52in1 volumes and the DualSense's light bar, triggers, haptics and touchpad;
  - every player-facing line from the book, right-to-left included.
- **Checks passed** (`PROGRESS.md`, rows A1-A12): 52in1's own `scripts/hub-check.mjs` (all 11
  cases, and its `--settings` run: the player's settings and the controller), the harness at 4
  players on a poor network, real two-player sessions through the hub's session page
  (`scripts/hub_session.mjs`), the catalogue's checker, the browser check at three window sizes
  in the three test languages, the game's suites and bots.
- **Deliverables:** the package `target/hub/Grand-Theft-Freeway-BX-package.zip` (not
  committed: `scripts/gtf-hub-package.sh --model NAME --effort LEVEL` remakes it) and
  `dist/GrandTheftFreeway-BX.html` (the final code; committed three times this run, PROGRESS →
  Decisions). Both were sent to the user.
- **On 52in1.com since 2026-11-29** (52in1 `3ef2a077`, at the owner's word): imported with
  `pnpm ingest`, translated into the first nine languages (Sonnet 5.5 at medium), deployed.
  A new build goes on the same way (`docs/gtf/HUB.md`, *The package*).
- **Phones and tablets play the game** with an on-screen controller (`TouchMode::Pad`,
  `pav_kit::touch_pad`; PLAN.md §5.8; `docs/gtf/HUB.md`, *Phones and tablets*). Every button is on
  the screen with the prompts' glyphs, and a thumb on each half is a stick. The page's tags
  include `touch`. Before, a phone only watched the attract loop.
- **Codex's review of PR #5** found one more bug, fixed (`beb7b7d`): the on-screen controller
  kept a finger held through a focus loss. 52in1's new `hub-check --touch` passes since
  `a406094` (a tap moves on from the boot card).
- **Codex's review of PR #3:** five findings, all real. The game's three are fixed (completion,
  a cash round's phone, ghosts on foot while driving). Upstream's two, in shared-world co-op, are
  written up to report (`docs/gtf/ENGINE_ANALYSIS.md` §6b).
- **The build on 52in1 is this round's** (52in1 `40dc02bf`, deployed: Workers build `940a0a3d`, success, 15:40 UTC), put on in place: a new build
  can't go through `pnpm ingest` (`docs/gtf/HUB.md`, *The package*).
- **In `main` since 2026-11-30, this round too:** squashed from PR #5 and then PR #6, merged at the
  owner's word. The hashes the docs cite for them are their branches', on PR #5 and PR #6
  (`git fetch origin pull/5/head`, `pull/6/head`).
- **In `main` since 2026-11-29** as one squashed commit (PR #3, merged at the owner's word). The
  hashes the docs cite for session 6 are its branch's, on PR #3 (`git fetch origin pull/3/head`).
  The next session starts from `main`.
- **Next, the owner's:** `pnpm strips:upload` in 52in1 for the covers' big frames (needs
  wrangler); whether the game joins a hand-picked shelf; and the offer upstream with the two co-op
  bugs to report (`docs/gtf/ENGINE_ANALYSIS.md` §6b; PLAN.md §10.6).

## How to check it
```sh
export CARGO_BUILD_JOBS=4
cargo build --release --locked -p gtf_app && alias gtf=./target/release/gtf
cargo test --release -p gtf_game              # the game's suites; long bot runs are #[ignore]d
GTF_SEEDS=5 cargo test --release -p gtf_game --test session    # the moments on five seeds
GTF_SEEDS=5 cargo test --release -p gtf_game --test missions -- --ignored story_ activity_ --test-threads 3
gtf perf view=all split=true                  # every reference view within its budgets
printf 'load scene=freeway/moment/freeway-gap\nplay bot=true ticks=380\ncapture hud=true out=out/gap.png\n' | gtf repl
```
The page and its 52in1 checks: `docs/gtf/HUB.md` → *Testing* (52in1's `hub-check.mjs` from a
scratch copy of its checkout, `scripts/hub_session.mjs`, `scripts/gtf-browser-check.mjs`).

## Known issues
`PROGRESS.md` → Open issues is the full list. The ones a player or the hub might meet:
- On SwiftShader (no GPU) the page draws well under a frame a second (a CPU renderer gets a
  tenth of a megapixel and no outlines); a round still keeps time (its logic runs between
  frames), pad presses between frames are latched, and every 52in1 check passes there. A real
  GPU is the player's case; this cloud has none.
- The page ships without `wasm-opt`: Ubuntu's binaryen 108 breaks wasm-bindgen's externref
  table, and `scripts/build-web.sh` refuses it (a newer binaryen was not tried here). It leaves
  out the wasm's function names instead (`--no-names`, 0.9 MB).
- **Room for the translations is about 0.8 MiB:** with all 79 languages the 52in1 page would be
  about 24.2 MiB of its 25 (each language repeats the book's long ids; 52in1's own translations
  measure 1.6 bytes a character on average). Keep the line book about its size: SPNN's ads and
  its live traffic and weather reports stay English for this reason (`docs/gtf/HUB.md`).
- Dense traffic can still lock a junction box; bot chases are chaotic, so re-run every mission
  and activity on five seeds after touching traffic, the police or the bots (`GTF_SEEDS=5`).
- After a fall beside a building the death camera can sit against the wall; no heat haze;
  helicopter canopies are opaque; the freighter reference view puts the player in the water.

## Working notes
- **Builds:** 4 vCPU, a fixed disk allowance: `CARGO_BUILD_JOBS=4`; test binaries are about
  120 MB each, so run the workspace's tests crate by crate.
- **Cloud containers:** sessions on the `gtav-cco55-shardfall` cloud environment get the
  toolchain and tools from its setup script before Claude starts. Chromium needs
  `CHROMIUM_KEEP_GL_SWITCHES=1` for SwiftShader's WebGPU; Wine needs `TMPDIR` unset.
- **52in1 and Shardfall are pushed to only at the owner's word** (on 2026-11-29 the owner asked
  for this game to go onto 52in1, and it went in by 52in1's own CLAUDE.md: `pnpm ingest`, the
  translations, a PATCH-NOTES line, `pnpm test` on Node 24 (`/opt/node24`), a push to its
  `main`, which deploys). Otherwise test 52in1's scripts in a scratch copy of its checkout.
- **Looking at things:** script the REPL (`printf 'load scene=...\nstep ticks=...\ncapture
  hud=true out=...\n' | gtf repl`) and open every image; `play bot=true ticks=N` lets a
  mission's or moment's bot drive first; `lines lang=ar-XB` shows a test language.
- **Determinism:** state lives in `Freeway` (serde) or entities; randomness only from
  `sim.state.rng`; snapshots and replay are exact (`tests/replay.rs`).

## Source Information (also in `README.md`)
Initial date 2026-10-17; SOURCE *Grand Theft Auto V*; GAME ENGINE Pavilion (Shardfall,
https://github.com/michaelcrosato/shardfall, vendored at `0098196` and updated to `d199a74` on
2026-11-29); environment Claude Code in an Anthropic cloud session on Linux. The model and effort
level are stated in the session's chat reports and in the 52in1 page's `hub:model` and
`hub:effort`, never in the repository.
