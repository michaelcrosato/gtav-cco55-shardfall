#!/usr/bin/env bash
# Captures a fixed set of the game's screens with the HUD, so two builds can be compared pair by
# pair (UPDATE_PLAN.md §4.4): the UI gallery's ten pages, the title and main menu, every
# reference view in content/freeway/views.toml, and live moments (on foot, driving, three stars,
# a mission, the gun store, the phone, the pause menu's tabs). Every scene loads with seed 1.
#
#   scripts/gtf-shots.sh OUT_DIR [GTF] [LANG]   # GTF defaults to target/release/gtf; LANG shows
#                                               # every screen in a language (en-XA, zh-XC, ar-XB)
#
# Out: OUT_DIR/*.png (960 x 540) and OUT_DIR/shots.log (the REPL's replies).
set -euo pipefail
cd "$(dirname "$0")/.."
out=${1:?usage: scripts/gtf-shots.sh OUT_DIR [GTF] [LANG]}
gtf=${2:-target/release/gtf}
lang=${3:-}
mkdir -p "$out"
shot() { echo "capture hud=true width=960 height=540 out=$out/$1.png"; }
views=$(sed -n 's/^name = "\(.*\)"/\1/p' content/freeway/views.toml)
{
	[[ -n $lang ]] && echo "lines lang=$lang"
	# The UI gallery: ten pages, R1 to the next.
	echo "load scene=freeway/gallery seed=1"
	echo "step ticks=20"
	for i in 0 1 2 3 4 5 6 7 8 9; do
		shot "gallery_$i"
		echo "input press=r1 ticks=2"
		echo "step ticks=20"
	done
	# The frontend: the title after the boot splash, then the main menu.
	echo "load scene=freeway seed=1"
	echo "step ticks=420"
	shot front_title
	echo "input press=cross ticks=2"
	echo "step ticks=40"
	shot front_menu
	# Live: on foot at the Proving Grounds; free roam; three stars; the gun store; the phone;
	# the pause menu and its tabs.
	echo "load scene=freeway/dev seed=1"
	echo "step ticks=120"
	shot live_dev_onfoot
	echo "load scene=freeway/roam seed=1"
	echo "step ticks=180"
	shot live_roam
	echo "input cmd=\"wanted 3\" ticks=1"
	echo "step ticks=600"
	shot live_wanted3
	echo "input cmd=\"wanted 0\" ticks=1"
	echo "input cmd=\"menu gun\" ticks=1"
	echo "step ticks=30"
	shot live_gun_store
	echo "input press=circle ticks=2"
	echo "step ticks=30"
	echo "input cmd=\"phone home\" ticks=1"
	echo "step ticks=30"
	shot live_phone
	echo "input cmd=\"phone close\" ticks=1"
	echo "step ticks=30"
	echo "input press=options ticks=2"
	echo "step ticks=30"
	for tab in 0 1 2 3 4; do
		shot "live_pause_$tab"
		echo "input press=r1 ticks=2"
		echo "step ticks=20"
	done
	# A mission's opening.
	echo "load scene=freeway/mission/m1_repo_man seed=1"
	echo "step ticks=600"
	shot live_mission_m1
	# Every reference view.
	for v in $views; do
		echo "load scene=freeway/view/$v seed=1"
		echo "step ticks=30"
		shot "view_$v"
	done
} | "$gtf" repl >"$out/shots.log" 2>&1
n=$(find "$out" -name '*.png' | wc -l)
echo "gtf-shots: $n captures in $out ($(grep -c '"error"' "$out/shots.log" || true) errors in shots.log)"
