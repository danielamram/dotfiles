#!/bin/bash

# @raycast.schemaVersion 1
# @raycast.title Claude in Project
# @raycast.mode silent
# @raycast.packageName Dev
# @raycast.icon 🤖
# @raycast.argument1 { "type": "text", "placeholder": "project" }

# Opens a Ghostty window in ~/dev/<project> or ~/Projects/<project> and starts claude.
# Exact folder name wins; otherwise the shortest name containing the text (case-insensitive).

q="$1"
dir=""
for root in ~/dev ~/Projects; do
  [ -d "$root/$q" ] && { dir="$root/$q"; break; }
done
if [ -z "$dir" ]; then
  dir=$(find ~/dev ~/Projects -mindepth 1 -maxdepth 1 -type d -iname "*$q*" \
    | awk -F/ '{ print length($NF) "\t" $0 }' | sort -n | head -1 | cut -f2)
fi
[ -z "$dir" ] && { echo "No project matches \"$q\""; exit 1; }

osascript - "$dir" >/dev/null <<'EOF'
on run argv
  tell application "Ghostty"
    activate
    set cfg to new surface configuration
    set initial working directory of cfg to item 1 of argv
    set initial input of cfg to "claude" & linefeed
    new window with configuration cfg
  end tell
end run
EOF

echo "Claude in $(basename "$dir")"
