#!/bin/zsh
# Run by launchd weekly (~/Library/LaunchAgents/com.danielamram.ghostty-update.plist).
# Runs update.sh, logs to ~/Library/Logs/ghostty-update.log, and notifies only
# when a new build was installed or something failed.
export PATH=/opt/homebrew/bin:/usr/bin:/bin:/usr/sbin:/sbin
log=~/Library/Logs/ghostty-update.log
out=$(~/dotfiles/ghostty/update.sh 2>&1); rc=$?
{ print "=== $(date)"; print -r -- $out; } >> $log
if (( rc != 0 )); then
  msg="Update failed: $(print -r -- $out | tail -1). Log: $log"
elif [[ $out == *Installed* ]]; then
  msg="$(print -r -- $out | grep Installed). Restart Ghostty to use it."
else
  exit 0
fi
osascript -e "display notification \"${msg//\"/'}\" with title \"Ghostty update\""
