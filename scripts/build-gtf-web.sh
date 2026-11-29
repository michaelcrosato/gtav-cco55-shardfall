#!/usr/bin/env bash
# Builds Grand Theft Freeway-BX for the browser as one self-contained page that runs from file://
# in Chrome or Edge (WebGPU): dist/GrandTheftFreeway-BX.html (PLAN.md §6.11). Needs the
# wasm32-unknown-unknown target and wasm-bindgen-cli at Cargo.lock's version (scripts/build-web.sh).
# Extra arguments go to scripts/build-web.sh (e.g. --out PATH).
# The page carries the game's line book (`gtf lines`: AI Hub Languages v1) and the fonts for every
# language's script (assets/fonts), and the game's emblem (content/freeway/emblem.svg) as its icon.
# scripts/gtf-hub-package.sh passes --hub, --model and --effort for 52in1's page.
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p dist target/web
cargo run -q --locked -p gtf_app --bin gtf -- lines out=target/web/gtf-lines.json >/dev/null
scripts/build-web.sh --single-file --package gtf_app --bin grand_theft_freeway --scene freeway \
	--title "Grand Theft Freeway-BX — Three crooks, one freeway, one perfect job" \
	--description "An open-world crime caper in Paloma Bay: steal any car, outrun five stars of police, switch between three crooks and pull the Freeway Job." \
	--theme-color "#ff7a3d" --header scripts/gtf-source-information.txt --icon content/freeway/emblem.svg \
	--lines target/web/gtf-lines.json --fonts assets/fonts --out dist/GrandTheftFreeway-BX.html "$@"
