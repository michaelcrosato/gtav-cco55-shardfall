#!/usr/bin/env bash
# Builds the browser version (WebAssembly + WebGPU). Output: target/web/{index.html,manifest.webmanifest,shardfall.js,shardfall_bg.wasm}
# Serve that folder over HTTP (e.g. `python3 -m http.server -d target/web`) and open it in Chrome or Edge.
# --single-file writes only target/web/<title>.html (shardfall.html): one page with the glue and gzipped wasm inside
#   that runs from file:// or any host (scripts/pack_single_html.py; also --title, --description, --theme-color,
#   --scene NAME for the start scene when the address names none, --header FILE for a comment at the top,
#   --out PATH, --icon FILE for an SVG or PNG emblem). --lines and --fonts carry the game's line book and fonts for its languages (Shardfall's
#   by default: `pav lines`, assets/fonts); --hub FILE, --session-mode MODE, --model NAME and --effort
#   LEVEL make the AI Hub's page (docs/AI_HUB.md).
# --wasm-opt runs binaryen's `wasm-opt -Oz` on the wasm first (a fifth off the wasm, a fifteenth off
#   the gzipped page; two minutes on four cores). It needs a binaryen newer than 108 (below).
# --no-names leaves the functions' names out of the wasm (wasm-bindgen --remove-name-section): about
#   a twentieth off the gzipped page, room for a game's translations. A crash still says what went
#   wrong and where (file:line), without the functions on the way there.
# --package NAME --bin NAME build another app binary (default: pav_app's shardfall), e.g. a game
#   built on the engine (scripts/build-gtf-web.sh); the JS glue keeps the name shardfall.js inside.
# Needs: rustup target add wasm32-unknown-unknown
#        cargo install wasm-bindgen-cli --version <the wasm-bindgen version in Cargo.lock>
set -euo pipefail
caller=$PWD
cd "$(dirname "$0")/.."
single=false
opt=false
names=()
pack=()
package=pav_app
bin=shardfall
lines=""
fonts=""
while (($#)); do
	case $1 in
	--single-file) single=true ;;
	--wasm-opt) opt=true ;;
	--no-names) names=(--remove-name-section) ;;
	--package | --bin)
		(($# > 1)) || { echo "build-web.sh: $1 needs a value" >&2; exit 2; }
		if [[ $1 == --package ]]; then package=$2; else bin=$2; fi
		shift
		;;
	--lines | --fonts)
		(($# > 1)) || { echo "build-web.sh: $1 needs a value" >&2; exit 2; }
		value=$2
		[[ $value != /* ]] && value=$caller/$value
		if [[ $1 == --lines ]]; then lines=$value; else fonts=$value; fi
		shift
		;;
	--title | --description | --theme-color | --scene | --header | --out | --hub | --session-mode | --model | --effort | --icon)
		(($# > 1)) || { echo "build-web.sh: $1 needs a value" >&2; exit 2; }
		value=$2
		[[ ($1 == --out || $1 == --header || $1 == --hub || $1 == --icon) && $value != /* ]] && value=$caller/$value
		pack+=("$1" "$value")
		shift
		;;
	*) echo "build-web.sh: unknown option $1 (options are listed at the top of $0)" >&2; exit 2 ;;
	esac
	shift
done
if ((${#pack[@]})) && ! $single; then
	echo "build-web.sh: ${pack[0]} needs --single-file" >&2
	exit 2
fi
cargo build --locked --profile dist --target wasm32-unknown-unknown -p "$package" --bin "$bin"
wasm=${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/dist/$bin.wasm
out=target/web
if $single; then
	bindgen=$(mktemp -d)
	trap 'rm -rf "$bindgen"' EXIT
	wasm-bindgen --target web --no-typescript "${names[@]}" --out-dir "$bindgen" --out-name shardfall "$wasm"
	if $opt; then
		# binaryen 108 (Ubuntu 24.04's) points wasm-bindgen's externref table export at the
		# function table (a multi-table bug): the page then fails as it starts ("Table.grow():
		# failed to grow table by 4"). Newer releases are untested here.
		v=$(wasm-opt --version | grep -o '[0-9]\+' | head -1)
		if ((v <= 108)); then
			echo "build-web.sh: --wasm-opt needs binaryen newer than $v (it breaks wasm-bindgen's externref table)" >&2
			exit 2
		fi
		before=$(stat -c %s "$bindgen/shardfall_bg.wasm")
		# (Only the features the module uses: with --all-features binaryen may write encodings
		# browsers reject, e.g. its pre-standard GC types in binaryen 108.)
		wasm-opt -Oz --detect-features "$bindgen/shardfall_bg.wasm" -o "$bindgen/opt.wasm"
		# A module the browser cannot compile is never packed (Node's V8 validates it).
		if command -v node >/dev/null; then
			node -e 'if (!WebAssembly.validate(require("fs").readFileSync(process.argv[1]))) { console.error("build-web.sh: wasm-opt wrote a module V8 rejects"); process.exit(1) }' "$bindgen/opt.wasm"
		fi
		mv "$bindgen/opt.wasm" "$bindgen/shardfall_bg.wasm"
		echo "wasm-opt -Oz: $before -> $(stat -c %s "$bindgen/shardfall_bg.wasm") bytes"
	fi
	# The line book as the page's game-lines block (AI Hub Languages v1), with the fonts for its
	# languages: Shardfall's own by default; another game passes its own with --lines and --fonts.
	if [[ $package == pav_app && -z $lines ]]; then
		cargo run -q -p pav_tools --bin pav -- lines out="$bindgen/game-lines.json" >/dev/null
		lines=$bindgen/game-lines.json
		fonts=${fonts:-assets/fonts}
	fi
	extra=()
	[[ -n $lines ]] && extra+=(--lines "$lines")
	[[ -n $fonts ]] && extra+=(--fonts "$fonts")
	python3 -I scripts/pack_single_html.py "$bindgen" "${extra[@]}" "${pack[@]}"
	exit
fi
rm -rf "$out"
mkdir -p "$out"
wasm-bindgen --target web --no-typescript "${names[@]}" --out-dir "$out" --out-name shardfall "$wasm"
cp web/index.html web/manifest.webmanifest "$out/"
ls -la "$out"
