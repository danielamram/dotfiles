#!/bin/zsh
# Sign a local Ghostty build with the Apple Development identity, so macOS
# keeps Accessibility and Screen Recording grants across rebuilds: TCC
# matches the bundle id + team, not the per-build hash of an ad-hoc signature.
# Usage: ~/dotfiles/ghostty/sign.sh /Applications/Ghostty.app
set -e
id="Apple Development"
# Nested frameworks and helpers first, then the app with its requirement.
codesign --force --deep --options runtime --preserve-metadata=entitlements -s "$id" "$1"
codesign --force --options runtime --preserve-metadata=entitlements -s "$id" \
  -r='designated => identifier "com.mitchellh.ghostty" and anchor apple generic and certificate leaf[subject.OU] = "P75UY3M282"' \
  "$1"
codesign --verify --deep --strict "$1"
codesign -dr - "$1" 2>&1 | tail -1
