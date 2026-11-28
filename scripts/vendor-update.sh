#!/usr/bin/env bash
# Updates the vendored Pavilion engine to a newer upstream commit as a real three-way merge
# (UPDATE_PLAN.md §4.3). scripts/vendor-engine.sh vendored the engine once; this script replays
# upstream's changes since the last pin onto the commit that holds the last vendored engine, on a
# branch of its own, mapping files exactly as vendor-engine.sh does:
#   - upstream README.md -> docs/ENGINE_README.md, CLAUDE.md -> docs/ENGINE_CLAUDE.md;
#   - pavilion-lite/ and this repository's own files (README.md, CLAUDE.md, PLAN.md,
#     PROGRESS.md, scripts/vendor-engine.sh) never touched; executable bits kept;
#   - docs/ENGINE_UPSTREAM.md records the new pin.
# Merge the branch into your working branch afterwards; git then merges against the right base,
# and the vendor branch's commit is the base for the next update.
#
#   scripts/vendor-update.sh [COMMIT]     # default: upstream main's head
#   then: git merge --no-ff vendor/shardfall-SHORT
set -euo pipefail

UPSTREAM=https://github.com/michaelcrosato/shardfall
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$root"
[[ -f docs/ENGINE_UPSTREAM.md ]] || { echo "vendor-update.sh: no docs/ENGINE_UPSTREAM.md (vendor first: scripts/vendor-engine.sh)" >&2; exit 1; }
old=$(sed -n 's/^- Commit: \([0-9a-f]\{40\}\).*/\1/p' docs/ENGINE_UPSTREAM.md | head -1)
[[ -n $old ]] || { echo "vendor-update.sh: no '- Commit: <sha>' line in docs/ENGINE_UPSTREAM.md" >&2; exit 1; }
# The commit holding the last vendored engine: the latest one that wrote the pin's line.
base=$(git log -1 --format=%H -G'^- Commit: [0-9a-f]{40}' -- docs/ENGINE_UPSTREAM.md)

tmp=$(mktemp -d)
trap 'git -C "$root" worktree remove --force "$tmp/wt" >/dev/null 2>&1 || true; rm -rf "$tmp"' EXIT
git init -q "$tmp/src"
git -C "$tmp/src" remote add origin "$UPSTREAM"
want=${1:-}
if [[ -z $want ]]; then
	GIT_LFS_SKIP_SMUDGE=1 git -C "$tmp/src" fetch -q --depth 1 origin main
	want=$(git -C "$tmp/src" rev-parse FETCH_HEAD)
fi
GIT_LFS_SKIP_SMUDGE=1 git -C "$tmp/src" fetch -q --depth 1 origin "$old" "$want"
new=$(git -C "$tmp/src" rev-parse "$want^{commit}")
[[ $new != "$old" ]] || { echo "vendor-update.sh: already at $old"; exit 0; }
short=${new:0:7}
branch=vendor/shardfall-$short
if git rev-parse -q --verify "refs/heads/$branch" >/dev/null; then
	echo "vendor-update.sh: branch $branch exists already" >&2
	exit 1
fi

map() { # upstream path -> path here ("" = skipped)
	case $1 in
	README.md) echo docs/ENGINE_README.md ;;
	CLAUDE.md) echo docs/ENGINE_CLAUDE.md ;;
	pavilion-lite/* | PLAN.md | PROGRESS.md | scripts/vendor-engine.sh) echo "" ;;
	*) echo "$1" ;;
	esac
}

git worktree add -q -b "$branch" "$tmp/wt" "$base"
expected=$tmp/expected
: >"$expected"
git -C "$tmp/src" diff --name-status --no-renames "$old" "$new" >"$tmp/changes"
while IFS=$'\t' read -r status path; do
	dest=$(map "$path")
	[[ -n $dest ]] || continue
	echo "$dest" >>"$expected"
	case $status in
	D) git -C "$tmp/wt" rm -q -- "$dest" ;;
	A | M | T)
		mkdir -p "$tmp/wt/$(dirname "$dest")"
		git -C "$tmp/src" show "$new:$path" >"$tmp/wt/$dest"
		mode=$(git -C "$tmp/src" ls-tree "$new" -- "$path" | awk '{print $1}')
		if [[ $mode == 100755 ]]; then chmod +x "$tmp/wt/$dest"; else chmod -x "$tmp/wt/$dest"; fi
		;;
	*) echo "vendor-update.sh: unexpected change '$status' for $path" >&2; exit 1 ;;
	esac
done <"$tmp/changes"

subject=$(git -C "$tmp/src" log -1 --format='%s' "$new")
date=$(git -C "$tmp/src" log -1 --format='%ad' --date=iso "$new")
sed -i -e "s|^- Commit: .*|- Commit: $new|" -e "s|^- Commit date: .*|- Commit date: $date|" \
	-e "s|^- Commit subject: .*|- Commit subject: $subject|" "$tmp/wt/docs/ENGINE_UPSTREAM.md"
if ! grep -q '^- Updated from: ' "$tmp/wt/docs/ENGINE_UPSTREAM.md"; then
	printf '%s\n' "- Updated from: ${old:0:7} by scripts/vendor-update.sh (a three-way merge; the vendor branch's commit is the next update's base)" >>"$tmp/wt/docs/ENGINE_UPSTREAM.md"
else
	sed -i "s|^- Updated from: .*|- Updated from: ${old:0:7} by scripts/vendor-update.sh (a three-way merge; the vendor branch's commit is the next update's base)|" "$tmp/wt/docs/ENGINE_UPSTREAM.md"
fi
git -C "$tmp/wt" add -A
git -C "$tmp/wt" commit -q -m "engine: upstream shardfall $short over the vendored ${old:0:7}

Upstream's changes ${old:0:7}..$short ($subject), replayed by scripts/vendor-update.sh on the
commit that held the vendored engine (${base:0:7}), for a three-way merge."

# The replay must equal upstream's change set, path for path.
sort -u "$expected" >"$tmp/expected.sorted"
git diff --name-only --no-renames "$base" "$branch" | grep -vx 'docs/ENGINE_UPSTREAM.md' | sort -u >"$tmp/got.sorted"
if ! diff -q "$tmp/expected.sorted" "$tmp/got.sorted" >/dev/null; then
	echo "vendor-update.sh: the replay differs from upstream's change set:" >&2
	diff "$tmp/expected.sorted" "$tmp/got.sorted" >&2 || true
	exit 1
fi
echo "vendor-update.sh: $branch = upstream ${old:0:7}..$short over ${base:0:7} ($(wc -l <"$tmp/expected.sorted") files)"
echo "next: git merge --no-ff $branch"
