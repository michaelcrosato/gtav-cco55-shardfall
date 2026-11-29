#!/usr/bin/env bash
# 52in1's three frames of Grand Theft Freeway-BX (AI Hub Catalogue v1, *The screenshots*): 1920 x
# 1440 baseline JPEGs at quality 90, taken by the game itself (`gtf capture`: the same game and
# renderer as the page, on lavapipe here) at chosen moments, with the moments' bots at the wheel, so
# every run gives the same frames. In English, outside a session, nothing over them but the game's.
#
#   scripts/gtf-hub-covers.sh OUT_DIR [GTF]     # GTF defaults to target/debug/gtf
#
# 0.jpg  the title screen over the city
# 1.jpg  the Freeway Gap stunt jump, in the air over the harbor road (moment freeway-gap, 6.3 s in)
# 2.jpg  a three-star night under the SPPD helicopter: the escape moment at 23:30 with three stars,
#        16 s without moving, the cruisers and officers closing in on the Kaze, seen from a still
#        camera in the road ahead of it (the game's `photo` command)
# Look at every frame before handing it in (never a loading, blank or debug screen; no two alike).
set -euo pipefail
cd "$(dirname "$0")/.."
out=${1:?usage: scripts/gtf-hub-covers.sh OUT_DIR [GTF]}
gtf=${2:-target/debug/gtf}
mkdir -p "$out"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
shot() { echo "capture hud=true width=1920 height=1440 out=$tmp/$1.png"; }
{
	echo "load scene=freeway seed=1"
	echo "step ticks=420"
	shot 0
	echo "load scene=freeway/moment/freeway-gap seed=1"
	echo "play bot=true ticks=380"
	shot 1
	echo "load scene=freeway/moment/lose-the-cops seed=1"
	echo 'input cmd="time 23:30" ticks=2'
	echo 'input cmd="wanted 3" ticks=2'
	echo "input ticks=956"
	echo 'input cmd="photo 57 2.6 -166 54 9.5 -125 56" ticks=1'
	shot 2
} | "$gtf" repl >"$tmp/covers.log" 2>&1
if grep -q '"error"' "$tmp/covers.log"; then
	cat "$tmp/covers.log" >&2
	exit 1
fi
for i in 0 1 2; do
	convert "$tmp/$i.png" -strip -interlace none -sampling-factor 4:2:0 -quality 90 "$out/$i.jpg"
	echo "$out/$i.jpg: $(identify -format '%w x %h, %[interlace], quality %Q' "$out/$i.jpg"), $(stat -c %s "$out/$i.jpg") bytes"
done
