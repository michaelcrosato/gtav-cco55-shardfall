#!/usr/bin/env bash
# Makes Grand Theft Freeway-BX's package for 52in1 (AI Hub Catalogue v1; docs/gtf/HUB.md) and
# checks it with the hub's own checker:
#
#   scripts/gtf-hub-package.sh --model "NAME" --effort LEVEL [--hub-checkout DIR] [--no-covers]
#
# target/hub/package/
#   games/Grand-Theft-Freeway-BX.html          the game in one file with 52in1's head: the tags
#                                              from content/freeway/hub.json, the session client,
#                                              the line book and the fonts (build-gtf-web.sh)
#   covers/grand-theft-freeway-bx/0..2.jpg     three 1920 x 1440 frames (gtf-hub-covers.mjs)
# target/hub/Grand-Theft-Freeway-BX-package.zip   the folder, zipped, to hand over
#
# --model is the model that wrote this build as its maker names it (`Claude Opus 5.5`) and
# --effort the effort it ran at: they go into hub:model and hub:effort, never into the
# repository. The checker is lib/hub/catalogue-check.mjs from a 52in1 checkout (default
# ../52in1); --no-covers keeps the frames already in the package (they take 15 minutes).
set -euo pipefail
cd "$(dirname "$0")/.."
model=""
effort=""
hub=../52in1
covers=true
while (($#)); do
	case $1 in
	--model) model=$2; shift ;;
	--effort) effort=$2; shift ;;
	--hub-checkout) hub=$2; shift ;;
	--no-covers) covers=false ;;
	*) echo "gtf-hub-package.sh: unknown option $1" >&2; exit 2 ;;
	esac
	shift
done
[[ -n $model ]] || { echo "gtf-hub-package.sh: --model NAME (the model that wrote this build)" >&2; exit 2; }
[[ -n $effort ]] || { echo "gtf-hub-package.sh: --effort LEVEL (how the build that ships ran)" >&2; exit 2; }
[[ -f $hub/lib/hub/catalogue-check.mjs ]] || { echo "gtf-hub-package.sh: no 52in1 checkout at $hub" >&2; exit 2; }
file=Grand-Theft-Freeway-BX
slug=grand-theft-freeway-bx
pkg=target/hub/package
mkdir -p target/hub/pages
scripts/build-gtf-web.sh --wasm-opt --hub content/freeway/hub.json --model "$model" --effort "$effort" --out "target/hub/pages/$file.html"
old_covers=$(mktemp -d)
trap 'rm -rf "$old_covers"' EXIT
[[ -d $pkg/covers/$slug ]] && cp -r "$pkg/covers/$slug/." "$old_covers/"
rm -rf "$pkg"
mkdir -p "$pkg/games" "$pkg/covers/$slug"
cp "target/hub/pages/$file.html" "$pkg/games/$file.html"
if $covers; then
	node scripts/gtf-hub-covers.mjs "$pkg/games/$file.html" "$pkg/covers/$slug"
else
	cp -r "$old_covers/." "$pkg/covers/$slug/"
fi
ls -la "$pkg/games" "$pkg/covers/$slug"
node "$hub/lib/hub/catalogue-check.mjs" "$pkg"
(cd target/hub && rm -f "$file-package.zip" && zip -qr "$file-package.zip" package)
ls -la "target/hub/$file-package.zip"
