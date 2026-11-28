# Engine upstream

The Pavilion engine in this repository (crates/pav_*, anim/, assets/, rooms/, game/, store/, tools/,
web/, scripts/ and the engine docs in docs/) was vendored from the Shardfall repository and is
modified here for Grand Theft Freeway-BX (see PLAN.md, "Engine extensions").

- Upstream: https://github.com/michaelcrosato/shardfall
- Commit: d199a741ff91de1283322ff2abdddda8b74d0887
- Commit date: 2026-11-19 11:16:13 -0700
- Commit subject: On 52in1's wall: v10 (the map fix) replaces v9 (#107)
- Workspace version: 0.1.0 (Rust 1.98.1, wgpu 30, rapier 0.36, egui 0.36, glam 0.33, cpal 0.18)
- Left out: pavilion-lite/ (frozen; the upstream leaves it out of handoffs too)
- Moved: README.md -> docs/ENGINE_README.md, CLAUDE.md -> docs/ENGINE_CLAUDE.md

Engine changes made here are committed separately with an `engine:` prefix so they can be offered
upstream as a patch series (`git log --grep '^engine:'`).
- Updated from: 0098196 by scripts/vendor-update.sh (a three-way merge; the vendor branch's commit is the next update's base)
