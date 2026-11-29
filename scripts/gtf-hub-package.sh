#!/usr/bin/env bash
# Makes Grand Theft Freeway-BX's package for 52in1 (AI Hub Catalogue v1; docs/gtf/HUB.md) and
# checks it with the hub's own checker:
#
#   scripts/gtf-hub-package.sh --model "NAME" --effort LEVEL [--hub-checkout DIR]
#
# target/hub/package/
#   games/Grand-Theft-Freeway-BX.html          the game in one file with 52in1's head: the tags
#                                              from content/freeway/hub.json, the session client,
#                                              the line book and the fonts (build-gtf-web.sh;
#                                              no function names: room for the translations)
#   covers/grand-theft-freeway-bx/0..2.jpg     three 1920 x 1440 frames (gtf-hub-covers.sh)
# target/hub/Grand-Theft-Freeway-BX-package.zip   the folder, zipped, to hand over
#
# --model is the model that wrote this build as its maker names it (`Claude Opus 5.5`) and
# --effort the effort it ran at: they go into hub:model and hub:effort, never into the
# repository. The checker is lib/hub/catalogue-check.mjs from a 52in1 checkout (default
# ../52in1). Look at the three covers before handing the package over.
set -euo pipefail
cd "$(dirname "$0")/.."
model=""
effort=""
hub=../52in1
while (($#)); do
	case $1 in
	--model) model=$2; shift ;;
	--effort) effort=$2; shift ;;
	--hub-checkout) hub=$2; shift ;;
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
scripts/build-gtf-web.sh --no-names --hub content/freeway/hub.json --model "$model" --effort "$effort" --out "target/hub/pages/$file.html"
cargo build -q --locked -p gtf_app --bin gtf
rm -rf "$pkg"
mkdir -p "$pkg/games" "$pkg/covers/$slug"
cp "target/hub/pages/$file.html" "$pkg/games/$file.html"
scripts/gtf-hub-covers.sh "$pkg/covers/$slug" target/debug/gtf
ls -la "$pkg/games" "$pkg/covers/$slug"
node "$hub/lib/hub/catalogue-check.mjs" "$pkg"
(cd target/hub && rm -f "$file-package.zip" && zip -qr "$file-package.zip" package)
ls -la "target/hub/$file-package.zip"
