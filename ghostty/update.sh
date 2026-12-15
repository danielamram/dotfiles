#!/bin/zsh
# Update the local Ghostty build to a new release, keeping the RTL patch.
# Usage: ~/dotfiles/ghostty/update.sh [tag]   (default: latest vX.Y.Z tag)
# Stops before touching /Applications if the patch, build or tests fail.
set -euo pipefail

src=~/dev/ghostty-bidi
patch=~/dotfiles/ghostty/rtl.patch
app=/Applications/Ghostty.app
backups=~/Applications/ghostty-backups.noindex

cd $src
git fetch -q --tags origin
tag=${1:-$(git tag -l 'v[0-9]*' | sort -V | tail -1)}
installed=$($app/Contents/MacOS/ghostty +version | awk '/^Ghostty/ {print $2; exit}')
if [[ -z ${1:-} && $installed == ${tag#v}-* ]]; then
  echo "Already on $tag ($installed)."; exit 0
fi
if [[ -n $(git status --porcelain --untracked-files=no) ]]; then
  echo "$src has uncommitted changes; commit or stash them first."; exit 1
fi

echo "==> Patching $tag"
git checkout -q -B rtl-$tag $tag
if ! git apply --3way $patch; then
  echo "The patch no longer applies to $tag. Fix the conflicts in $src (branch rtl-$tag),"
  echo "commit, then rerun. Nothing was installed."; exit 1
fi
git commit -qam "renderer: display-only RTL reordering ($tag)"

echo "==> Testing"
nice -n 15 zig build test -Dtest-filter=bidi
echo "==> Building"
nice -n 15 zig build -Doptimize=ReleaseFast

echo "==> Installing (old build kept in $backups)"
mkdir -p $backups
mv $app "$backups/Ghostty $installed.app"
ditto zig-out/Ghostty.app $app
~/dotfiles/ghostty/sign.sh $app
git diff $tag HEAD -- src > $patch

echo "Installed $($app/Contents/MacOS/ghostty +version | awk '/^Ghostty/ {print $2; exit}')."
echo "Restart Ghostty (Cmd-Q, reopen). Commit the refreshed patch in ~/dotfiles if it changed."
