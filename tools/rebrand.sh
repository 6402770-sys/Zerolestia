#!/usr/bin/env bash
# Gives a tree of Smooth Desktop the identity of Zerolestia. It can be repeated: running it twice changes nothing.
#
# It helps to bring news from upstream with few conflicts: apply it to upstream/main on a separate branch first,
# and only then merge that branch (see docs/PLAN.md, "Bringing changes from upstream").
#
# Nothing Windows sees may coincide with an installed Smooth Desktop: exe, data folder, mutex, window classes,
# registered messages, scheduled tasks and registry keys. The names of the crates (smooth-*) stay.
set -euo pipefail
cd "$(dirname "$0")/.."

mapfile -d '' files < <(find crates -type f \( -name '*.rs' -o -path '*/lang/*.txt' \) -print0)
perl -CSD -Mutf8 -i -pe '
  s/laroping\/smooth-desktop/6402770-sys\/Zerolestia/g;
  s/Smooth contributors/\x{1}/g;
  s/Smooth Desktop/Zerolestia/g;
  s/SmoothDesktop/Zerolestia/g;
  s/smooth-desktop/zerolestia/g;
  # Helpers get another prefix: the code finds its own processes by "starts with zerolestia".
  s/\bsmooth-(shell|keys)\b/zero-$1/g;
  s/\bSmooth-Shell\b/Zero-Shell/g;
  s/smooth-(apps-watch|arguments|update|probe)-/zerolestia-$1-/g;
  # Window classes, properties, messages and mutexes: always inside a string.
  s/"Smooth(?=[A-Z])/"Zerolestia/g;
  s/(Local\\{1,2})Smooth(?=[A-Z])/$1Zerolestia/g;
  s/"Smooth (keys|test|Screenshot)/"Zerolestia $1/g;
  s/(Program Files\\{1,2})Smooth(?=\\)/$1Zerolestia/g;
  s/folder\("ProgramFiles", "Smooth"\)/folder("ProgramFiles", "Zerolestia")/g;
  # What Files and Task Manager share between processes.
  s/(Local\\{1,2})(WinRust|RTaskMgr)/$1Zerolestia-$2/g;
  s/"RTaskMgr-(Activate-Window|Main-Window)/"Zerolestia-RTaskMgr-$1/g;
  s/\bSoftware(\\{1,2})WinRust\b/Software$1Zerolestia$1WinRust/g;
  s/\bSMOOTH_(HOME|TEST|SCREEN|HOPS)\b/ZEROLESTIA_$1/g;
  s/\x{1}/Smooth contributors/g;
' "${files[@]}"
for kind in ico manifest; do
  if [ -f "crates/shell/res/smooth-desktop.$kind" ]; then mv "crates/shell/res/smooth-desktop.$kind" "crates/shell/res/zerolestia.$kind"; fi
done
perl -i -pe 's/SmoothDesktop|Smooth Desktop/Zerolestia/g; s/smooth-desktop/zerolestia/g' crates/shell/res/zerolestia.manifest
perl -i -pe 's/^name = "smooth-desktop"/name = "zerolestia"/' crates/shell/Cargo.toml
