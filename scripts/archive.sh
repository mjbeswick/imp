#!/bin/sh
# usage: scripts/archive.sh [--check] [--base <rev>] <change>
# Archives an OpenSpec change, refusing when a requirement it modifies has
# changed in the main spec since the change was proposed: archiving would
# overwrite that newer text. --check reports without archiving. --base <rev>
# compares with the main spec at <rev>: use it only after updating the
# change's MODIFIED blocks to the spec at that revision.
set -e
cd "$(dirname "$0")/.."
check=
base=
while :; do
    case $1 in
        --check) check=1; shift ;;
        --base) [ -n "$2" ] || { echo "--base needs a revision" >&2; exit 2; }; base=$2; shift 2 ;;
        *) break ;;
    esac
done
change=$1
dir=openspec/changes/$change
[ -d "$dir" ] || { echo "no change $change" >&2; exit 2; }

# The commit that first added the change folder, unless --base names one.
if [ -n "$base" ]; then
    base=$(jj log --no-graph -r "$base" -T 'commit_id' 2>/dev/null) || { echo "unknown revision for --base" >&2; exit 2; }
else
    base=$(jj log --no-graph --reversed -r "files(\"$dir\")" -T 'commit_id ++ "\n"' | head -1)
fi
[ -n "$base" ] || { echo "$change is not committed yet" >&2; exit 2; }

# Print one requirement's block, from its header to the next header.
block() {
    awk -v want="### Requirement: $1" '
        $0 == want { on = 1; print; next }
        on && /^###? / { exit }
        on { print }'
}

stale=$(for delta in "$dir"/specs/*/spec.md; do
    [ -f "$delta" ] || continue
    cap=$(basename "$(dirname "$delta")")
    main=openspec/specs/$cap/spec.md
    [ -f "$main" ] || continue
    awk '/^## /{m = ($0 == "## MODIFIED Requirements")}
         m && /^### Requirement: /{sub(/^### Requirement: /, ""); print}' "$delta" |
    while IFS= read -r name; do
        now=$(block "$name" < "$main")
        then=$(jj file show -r "$base" "$main" 2>/dev/null | block "$name")
        if [ "$now" != "$then" ]; then
            echo "stale: $cap: $name changed since $change was proposed" >&2
            echo x
        fi
    done
done)

if [ -n "$stale" ]; then
    echo "rebase the change's MODIFIED blocks on the current spec, then retry with --base @-" >&2
    exit 1
fi
[ -n "$check" ] && { echo "$change: no stale requirements"; exit 0; }
openspec archive "$change" --yes
