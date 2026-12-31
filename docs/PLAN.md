# Plan

What the project is: [SPEC.md](SPEC.md). Where it stands: [HANDOFF.md](../HANDOFF.md).

## Phases

| | Phase | Done when | State |
|---|---|---|---|
| F0 | Base: a fork of Smooth Desktop with its own identity | It builds, passes the tests and runs beside an installed Smooth without touching it | Done |
| F1 | Prototype of the frame with one panel | It looks like Caelestia and costs no processor time while still, neither its own nor the compositor's | Done |
| F2 | Frame in the shell, and a **united** bar | The frame reserves its four sides, hides in full screen and can be switched off. The bar can be united, made of pills or of islands | Done, also in place of the Windows taskbar |
| F3 | Panels that flow | Dashboard at the top, notifications and quick settings on the right, launcher at the bottom. With mouse, dragging and keyboard | Done on the user's PC. Still to be tried with several monitors and another scale |
| F4 | Searching the whole PC | `AppData` and any other folder turn up, within the budget. Does not depend on F2 or F3 | Done 2026-12-30 |
| F4b | The style of the Caelestia video, with the bar at the bottom | Colours from the wallpaper, panel with tabs, Start as a list, small panels at the edge | Done 2026-12-30. Still to be tried with several monitors and another scale |
| F4c | Ideas from yasbelestia, the three groups the user chose | Wallpaper Engine, a fuller top panel, more tools at the right edge | Done 2026-12-30. Still to be tried with several monitors and another scale |
| F4d | Fixes and requests from the user with the shell in use | Panels do not close by themselves, lyrics in the style of Spicy Lyrics, Start with categories, own colours | Done 2026-12-30. Still to be tried with several monitors and another scale |
| F5 | What is worth taking from ZeroBar and ZeroStart | The list is agreed with the user, and done | Done 2026-12-30: snippets, arranging windows, units, Ctrl+K and walking through folders. Tried by the user on their own keyboard |
| F6 | First stable version | Installer, and a week of daily use without trouble. Importing settings was left out by the user's decision | Under way since 2026-12-30: installer, icon and log of runs are done. The week is still to come |
| F7 | Vertical bar | Last, after F6 | |

Left out of F5 because the user did not choose them: quicklinks with `{query}`, own commands, a server monitor and the dynamic bar of ZeroBar.

## Measurements of F1

`tools/frame-cost.ps1`, release build, 7 s per mode, Ryzen 7 9800X3D (16 threads), 2560×1440 at 180 Hz, with the desktop
in use. Processor time as a percentage of the whole PC. In every mode the process itself used 0 ms.

| | `dwm.exe`, first version | `dwm.exe`, final version | GPU, final |
|---|---|---|---|
| The desktop alone | 1.10 % | 0.86 % | 5 % |
| Empty window | 0.94 % | 0.99 % | 6 % |
| Frame, still | **3.39 %** | 0.98 % | 6 % |
| Panel open, still | 3.30 % | 1.03 % | 6 % |
| Opening and closing without a pause | 3.40 % | 1.22 % | 6 % |

The memory of the prototype (13-16 MB, against 7 MB of the empty window) includes loading text and Direct2D, which the shell
already has loaded. What the frame adds to the shell is measured in F2.

## Measurements of F2

`tools/shell-cost.ps1`, release build with `--try`, 8 s at rest per mode, same PC, with Smooth Desktop open at the same time.

| | `dwm.exe` | Own processor time | Private memory |
|---|---|---|---|
| Without Zerolestia | 0.52 % | | |
| Pills, no frame | 0.87 % | too little to measure | 29.7 MB |
| Pills, with a frame | 1.04 % | too little to measure | 31.2 MB |
| United, with a frame | 0.81-0.85 % | too little to measure | 32.5-34.0 MB |
| United, with a frame, solid | 0.57 % | too little to measure | 30.8 MB |

Between two equal runs memory varies by some 2 MB and `dwm.exe` by 0.1 points, so the cost of the frame is close to the noise.

## Measurements of F3

Release build with `--try`, united bar with a frame, 8 s per row, same PC, with the real shell open at the same time and music playing. Own processor
time as a percentage of the whole PC. The counter of Windows moves in steps of 16 ms, that is 0.012 points per row.

| | Own processor time | Private memory |
|---|---|---|
| At rest | 0.04-0.05 % | 32.1 MB |
| Opening and closing four times in 6 s | 0.13 % | 46.6 MB |
| Top panel open, with numbers every second | 0.12 % | 48.6 MB |
| Right panel open | 0.04 % | 43.8 MB |
| At rest, after closing everything | 0.04 % | 28.7 MB |

At rest this run is over the goal of 0.03 %. It may be the music, since the wave in the bar listens to the sound, but it was not measured in
silence. `dwm.exe` was not measured either. After this, the numbers of the top panel went to every two seconds.

## Measurements of F4b

`fast` build with `--try`, 8 to 12 s per row, same PC, with the real shell open at the same time. Own processor time as a percentage of the whole PC. `dwm.exe` was not measured.

| | Own processor time | Private memory |
|---|---|---|
| At rest | 0.024-0.027 % | 31.4 MB |
| Overview tab | 0.17 % | 39.6 MB |
| Performance tab | 0.15 % | 38.8 MB |
| Music tab, with sound and the rays moving | 0.13 % | 36.7 MB |
| The first seconds after closing the panel for the first time | 0.06-0.08 % | 28.9-42.5 MB |
| After opening and closing it twice more | 0.009 % | |
| The real shell, with the user at the PC and the music paused | 0.047-0.051 % | 31-34 MB |

Going through the strip of wallpapers, memory reached 65.6 MB for a moment. The GIF is not in the table: up to 64 frames are kept, only while the
Music tab is open, and the compositor plays them.

## Measurements of F4c

`fast` build with `--try`, 5 to 8 s per row, same PC, with the real shell open at the same time. Here processor time is counted in **cycles**
(`QueryProcessCycleTime`). The counter used before moves in steps of 15 ms, misses short work and gives lower numbers: it went as far as
0.000 % with the lyrics moving. So this table does not compare with the ones above. `dwm.exe` was not measured.

| | Own processor time | Private memory |
|---|---|---|
| At rest, F4b and F4c at once, first round of 20 s | F4b 0.045 %, F4c 0.044 % | 21.6 and 22.0 MB |
| At rest, F4b and F4c at once, second round | F4b 0.057 %, F4c 0.055 % | 27.8 and 28.2 MB |
| Overview tab | 0.14 % | 41.9 MB |
| Performance tab | 0.16 % | 43.8 MB |
| Music tab, with sound and lyrics | 0.11 % | 44.1 MB |
| Right edge open | 0.05 % | 45.4 MB |
| Before opening anything, and after opening and closing everything | 0.038 % and 0.045-0.053 % | 31.6 and 32.4 MB |

F4c adds nothing at rest. With the exact count, rest is over the goal of 0.03 %, as F4b was; with the earlier counter it gives
0.018-0.024 %. What that remainder is has yet to be found out (the bar looks at processor and memory every 2 s).

## Measurements of F4d

As in F4c: `fast` build with `--try`, counting cycles, with the real shell open and the PC in use.

| | Own processor time | Private memory |
|---|---|---|
| At rest, F4c and F4d at once, first round of 20 s | F4c 0.053 %, F4d 0.049 % | 27.2 and 27.4 MB |
| At rest, F4c and F4d at once, second round | F4c 0.046 %, F4d 0.052 % | 26.5 and 26.6 MB |
| Lyrics word by word | 0.107-0.118 % | 41-47 MB |
| Measured again on 2026-12-31, with a cover | 0.46 % | 47-48 MB |
| The same, after the background got a layer of its own and the page was painted once a second | 0.116 % | 49 MB |
| Start open, with results and a preview | | 58-66 MB |

Opening and closing Start (with a search), the top panel and the right one 35 times in a row: 36.0 MB at the beginning and, after a pause of 20 s
every seven rounds, 44.0, 42.3, 43.4, 48.8 and 44.5 MB. It does not add up. While opening without a pause there are peaks of up to 95 MB, given back on closing.

Searching by category takes 13 to 49 ms; the worst case (a single letter in Documents, 60 results), 235 ms.

Making the list of names of the whole PC for the first time takes about a minute and 8.6 s of processor time. To compare a new copy with
an old one, both must have it ready.

## Measurements of F5

As in F4d. The test copy does not watch the keyboard, so this does not include snippets at work.

| | Own processor time | Private memory |
|---|---|---|
| At rest, F4d and F5 at once, first round of 20 s | F4d 0.012 %, F5 0.020 % | 25.1 and 24.2 MB |
| At rest, F4d and F5 at once, second round | F4d 0.094 %, F5 0.014 % | 24.3 and 23.4 MB |

The real shell, two minutes after opening and with nobody at the PC: 0-0.02 % and 52.4 MB, with no snippets. While the user was using it, it reached 0.66 % and 98.6 MB, and gave them back.

Asking Windows whether a field is a password takes 1.1-1.6 ms (the first time, 8-17 ms).

## Measurements of F6

The release build, installed, with a snippet active. In use: 36-41 MB and 0.05-0.10 %. In the seconds with nobody at the PC: 37 MB and 0.000 %.

## Decisions

- **F5: the keyboard hook only passes the word on.** Each key goes to a separate thread that sleeps until one arrives; without snippets there is neither thread nor message. What was typed lives in the memory of that thread,
  never longer than the longest word, and is forgotten on a click, a change of window, a shortcut, Enter, Tab, arrows or a pause of five seconds ([typing.rs](../crates/platform/src/typing.rs)).
- **F5: never in passwords.** When a word is complete, Windows is asked whether the field is a password, in browsers too; if nobody answers, or the window answers and not the field, nothing is written. Chromium does that the first time it is asked, and that is how a snippet once got into a password.
  The downside: in a program that says nothing about its fields, snippets only work from Start, with `!`. Known password managers
  and programs that run as administrator are always left out.
- **F5: the text is written letter by letter**, not through the clipboard: what was copied stays as it was and nothing goes through its history. A new line is Shift+Enter, so that a chat does not send half a message.
- **F5: Win+Alt and not Ctrl+Alt**, which is AltGr on a Spanish keyboard. They come switched off because Windows already uses some of them (Win+Alt+number opens the list of that program in the taskbar).
- **F5: KB, MB and GB go by 1000**, and KiB, MiB and GiB by 1024, as in ZeroStart.
- **F4d: ideas were taken from Spicy Lyrics, not code** (it is AGPL-3.0). The sheet of lyrics is drawn once, and the compositor does the sweep,
  the blur and the scrolling ([verses.rs](../crates/compose/src/verses.rs)).
- **The moment of each word** comes from the `lyricsfile` of lrclib or from an `.lrc` with marks per word. Without either, the verse lights up as a whole (it used to be shared out by
  the length of each word, which looked out of step).
- **The clock of the compositor is not to be trusted** for anything that goes along with something else. Its animations were over 7.9 % sooner than told on a PC with a screen of 180 Hz: 8 s took 7.41 s.
  [pace.rs](../crates/compose/src/pace.rs) measures it.
- **What is large and does not change lies on a layer of its own** (`Out::back`). Painting is the work of the processor, and a page with a clock in it is painted again every second: the background of a song took 28 of its 30 ms.
- **Of many versions of the same lyrics, the one most agree with is taken.** Out of nine well-known songs, in six the first one found was 0.2 to 0.6 s away from the one that is taken now.
- **A colour picked by hand is used as it is**, only made lighter on dark glass if it could not be read. The one from the wallpaper still adapts.
- **F4c: ideas were taken from yasbelestia, not code.** It is MIT and written in QML on YASB; here it is written in Rust.
- **Wallpaper Engine** ([engine.rs](../crates/platform/src/engine.rs)) covers the Windows wallpaper with a window of its own. It is recognised by its title, which changes with the
  kind of wallpaper (`WPELiveWallpaper`, `WPEVideoWallpaper`). The current one is read from its `config.json`, the colours come from the preview, and
  its own command line is used to change it. Its files are never written to.
- **Lyrics come switched off.** They come from lrclib.net, which receives title, artist and length of what is playing, even if it is a video. They are only asked for while the
  Music tab is open.
- **Updates do not install themselves.** They are looked for when the right panel opens, every 6 hours at most; winget runs hidden and at low priority. The
  button opens a terminal with the command in plain sight.
- **What was not brought over:** tiling of windows (that is komorebi), the temperature of the processor (needs a driver and a task as SYSTEM), Claude usage (reads
  its key and uses an undocumented address) and a full-screen power menu.
- **Why not the shader of Caelestia.** It needs a device on the graphics card, and the author of Smooth measured 31 → 110 MB
  because of it. The joint in Caelestia is an exact arc of a circle, so a path with arcs gives the same shape
  ([fluid.rs](../crates/compose/src/fluid.rs)).
- **A panel is not a path that changes: it is ordinary glass cut at the edge of the frame.** The panel goes on for 320 px behind the edge and is
  cut right there, so opening it is sliding it. It has the same background and colour as the frame, which is why no seam shows and no area is
  doubled. The arcs of the joint are two small pictures at the sides ([seam.rs](../crates/compose/src/seam.rs)). It replaces the prototype of F1
  (`Fluid` in [fluid.rs](../crates/compose/src/fluid.rs), the example `frame` and `tools/frame-cost.ps1`), which drew every panel twice. The shell
  no longer uses that code and it can be deleted.
- **Thumbnails of windows are cut separately.** The window manager draws them on top of everything of ours. They slide with the
  panel and have their own cut at the edge ([thumbs.rs](../crates/compose/src/thumbs.rs)). At full speed they run up to 8 px ahead.
- **The glass of the frame is the blurred wallpaper, not what lies behind.** Windows do not enter the frame, so
  only the wallpaper is behind it. The islands at rest already did the same, with the same colours
  ([frame.rs](../crates/compose/src/frame.rs)).
- **What comes out of where.** The dashboard comes out of the side opposite the bar, and notifications with quick settings out of the right: both in
  all three shapes of the bar, as long as there is a frame. The panels of the bar come out of it only if it is united; with pills and islands they stay as in
  Smooth. "Floating panels" separates them with the united bar too.
- **Pointing opens after 170 ms**, and the panel leaves with the pointer. A click, a pull or the keyboard keep it open. Pushing it against its edge
  closes it.
- **Three zones in the bar, not free positions.** Each island is on the left, in the middle or on the right, and is ordered within its zone.
  A position in pixels would break with another monitor or scale, and whenever an island changes its width. If there is no room for three rows,
  they join into one. Everything in the middle, as always, is still the default.
- **Four reservations, four windows.** Windows lets each window reserve one side only. The bar uses its own, and the other three sides
  use invisible windows that exist just for that.
- **If the bar hides by itself, the frame stays**, thin on all four sides, and that edge is still reserved. In full screen everything goes.
- **Auto-update comes switched off** and points at `6402770-sys/Zerolestia`. To be switched on with the first release.
- **The settings of Smooth are not imported.** Smooth moved the folder of its previous version; that was taken out here, so that Zerolestia
  never touches the data of another program. In F6 the user decided to import nothing.
- **F6: `runs.txt` instead of a report.** One line when the shell opens, one with the reason and the cost when it ends, and one from the guard with the exit code
  ([diary.rs](../crates/core/src/diary.rs)). It names no file, window or program, and it is sent nowhere.
- **F4 without an administrator.** Names are read once and kept in a file ([names.rs](../crates/platform/src/names.rs)). After that, the
  NTFS journal tells which folders changed and only those are read again. Windows lets anybody read the journal with
  `FSCTL_READ_UNPRIVILEGED_USN_JOURNAL`: it gives numbers of folders, without names, and that is enough. The service of WinRust was not needed.
  - The journal of the test PC holds about 1.5 h, so it is looked at every 20 minutes (not during a game) and when Start or the search opens. If
    it no longer reaches back that far, everything is read again at low priority.
  - The file is not loaded into memory: it is mapped, and let go at the end of each search. What no longer exists is dropped when it would be shown.
  - A drive without a journal (exFAT, FAT32) is read again whole once a day. Not tested: the test PC has a single NTFS drive.
- **F4b: what could not be copied.** The tiling of windows belongs to Hyprland. The temperature of the processor asks for an administrator; that of the graphics card does not
  ([gpu.rs](../crates/platform/src/gpu.rs)). The drawings of Caelestia are not used: the picture beside the music is up to the user.
- **The strip of wallpapers does not list the Screenshots folder.** Private things tend to be there. It shows the current one and those of
  Windows, or the folder that is chosen.

Measured on the user's PC (one drive, 1.73 M files and 170 thousand folders):

| | |
|---|---|
| First reading of everything | 7.5 to 9 s, in the background (up to 32 s if nothing is in the memory of Windows) |
| Catching up after 20 min of use, builds included | 44 ms; with no changes, 1 to 3 ms |
| One search | 8 to 41 ms |
| File of names | 62 MB on disk |
| The real shell, a minute after reading everything | 30 MB of private memory and 0.000 % of the processor in 25 s |
| Private memory in a test copy | reading everything with Start open, 62 MB; after searching, 36 to 39 MB |

Compared with a reading from scratch after creating, moving and deleting folders: 170,062 folders in both, 4 of them different, all with files
that changed in those seconds. To repeat it: `cargo test --release -p smooth-platform --lib names -- --ignored --nocapture`.

## Bringing changes from upstream

`upstream` is Smooth Desktop, with pushing disabled. So that the renaming gives no conflicts:

1. `git fetch upstream`
2. On a separate branch from `upstream/main`: copy `tools/rebrand.sh`, run it and commit.
3. Merge that branch into `main`.

## Known problems

- **`perf::tests::pdh_counters_work_and_system_info_is_sane` fails on the user's PC.** Windows has the disk counters switched off there
  (`PhysicalDisk` and `LogicalDisk`); PowerShell gives the same error. The task manager will not show the activity of
  the disks on that PC. The code is that of upstream, unchanged.
- **The real shell reached 83 MB** with F4c, after an hour and a half of use (the limit is 60; nobody looked whether a panel was open). A test copy stays at 30-45 MB.
  The difference is five large blocks (17, 10, 10, 8 and 6 MB), like those left by a peak that could not be given back. What caused it is not known. It has
  to be looked at again after some real use.
- The tests of `rust-explorer` failed once while running next to three other packages, and which one failed was not written down. It did not happen again in 17
  runs in a row.
- Some 24 inherited texts are still in English in 13 languages (Spanish and Polish are complete).
- The real shell ended once, on 2026-12-30, having saved everything and without a crash report. Whether it was "Quit" is not known. Since F6, `runs.txt` writes down the reason.
