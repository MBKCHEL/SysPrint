#!/usr/bin/env bash
set -euo pipefail

REPO="${1:-.}"
OUT="${2:-$HOME}"
NAME="SysPrint"
BRANCH="main"

cd "$REPO"

HASH=$(git rev-parse --short "$BRANCH")

if TAG=$(git describe --tags --abbrev=0 "$BRANCH" 2>/dev/null); then
    AHEAD=$(git rev-list --count "$TAG".."$BRANCH")
    if [ "$AHEAD" -gt 0 ]; then
        VERSION="$TAG-$AHEAD-$HASH"
    else
        VERSION="$TAG-$HASH"
    fi
else
    VERSION="$HASH"
fi

BASE="$NAME-$VERSION"
mkdir -p "$OUT"

git bundle create "$OUT/$BASE.bundle" "$BRANCH" HEAD --tags

TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT
git clone --mirror "$(git remote get-url origin)" "$TMP/repo.git"
git -C "$TMP/repo.git" symbolic-ref HEAD "refs/heads/$BRANCH"
git -C "$TMP/repo.git" bundle create "$OUT/$BASE-mirror.bundle" HEAD --all

echo "Done:"
ls -lh "$OUT/$BASE.bundle" "$OUT/$BASE-mirror.bundle"
