# HANDOFF

Read this first. Updated at the end of every task.

**Language:** everything in the repository is in English (files, commit messages, pictures, description), by the user's decision. The chat with the user is in Spanish.

## State (2026-12-31)
F0 to F5 are done and confirmed by the user. **F6 is under way**: the week of daily use is still to come. F7 (vertical bar) has not begun: wait until the user asks for it.

F6, first stable version (the user decided: install it and start it with Windows, stop Smooth from starting, a public repository, an icon of its own, and **no** importing of settings from other programs):
- **Installing from the interface.** The last page of the welcome and Settings > About offer it if this copy is not the installed one (`State::install`, `Act::{WillInstall,Install}`,
  `install::{here,begin}`). The copy is written under another name and only then replaces the previous one.
- **`runs.txt`** in the data folder: when it opened, why it ended and what it cost (`core/src/diary.rs`, `shell/src/diary.rs`; `App::quit` takes the reason). The guard (`guard.rs`)
  adds the exit code, also when something killed it. This is what to look at during the week.
- **Its own icon:** a sphere with a tide and a moon (`res/zerolestia.ico`, and `mark` in `views/welcome.rs`, in the accent colour). Chosen among others; a Z was turned down.
- 29 inherited texts that were still in English are now in Spanish. In the other 13 languages (except Polish) some 24 are still in English.
- **Installed on the user's PC** (2026-12-30, 23:22): it runs from `%LOCALAPPDATA%\Programs\Zerolestia` and starts with Windows (task "Zerolestia"); the task of Smooth is disabled, nothing was deleted.
  With the release build: 36-41 MB and 0.05-0.10 % while the PC is in use, 0 % when it is not. To update it: `cargo build -p smooth-shell --release` and `target\install-real.ps1` from the user's terminal.
- **Published** at https://github.com/6402770-sys/Zerolestia, branch `main`. Commits carry the `noreply` address of GitHub (set in this repository). No release to download yet.
- Test: `target\install-test.ps1` installs, updates in place and uninstalls in a separate folder. **Not tested:** uninstalling the real copy (its questions, removing it from startup).

**Lyrics were out of step** (reported by the user on 2026-12-31). Four causes, all fixed:
- **The clock of the compositor.** On this PC every animation is over 7.9 % sooner than it is told to be, so the light got ahead of the voice within a line, by almost
  half a second at the end of a long one. `compose/src/pace.rs` measures it (at the start, and with every line) and `verses.rs` makes up for it. See it with
  `cargo run --release -p smooth-compose --example clock`.
- **The position in the song.** Corrections of less than 1.5 s were thrown away. Now 0.05 s counts. `core/src/clock.rs` (with tests) also knows about pauses, about players that go on without a word
  about where, and about the speed of playback.
- **Which lyrics.** `choose` in `core/src/lyrics.rs` compares every version that lrclib has of the same length and takes the one that most agree with, moved if it is off by more than 0.4 s.
  Word moments may come from a recording that differs only in how late it begins.
- **The moment of each word.** Most files of lrclib only say when a word begins, and were taken for files without words. They are read now. Without any moments, the line lights up as a whole: guessed
  moments looked out of step.
- Also, the glow of a held word was there from the beginning of its line. Checked with photographs of the test copy (`target\verses.ps1 -Fast`, then `node target/sweep.js`): each word lights up within 0.05 s.

**The Music tab used four times what it should** (2026-12-31): 0.46 % with the lyrics on show, now 0.12 %. Everything is painted by the processor (WARP), so what counts is how much is painted again:
- The colours of the cover behind the song were painted again with every second, 28 ms of processor each time. They are now a layer of their own under the page, painted once (`ui::Back`, `Out::back`, `Page::back`
  in `surface.rs`). The picture is the same, pixel by pixel.
- The page was painted twice a second, once for the song and once for the load of the processor, which it does not show. `views::topics` now goes by tab, and only Overview and Performance ask for the load every second.
- To look into such things: `target\verses.ps1 -Cost` (it lists the threads with `target\hot.ps1`). Many threads without a name that begin in `ntdll.dll` are WARP painting.

F5, the five things the user chose:
- **Snippets.** `;mail` in any program is replaced by its text (`{date}`, `{time}`, `{clipboard}`, `{enter}`); in Start, `!` lists them and Enter writes one
  into the window that was in front. Edited in Settings > Snippets. `core/src/snippets.rs` (what was typed, with tests) and `platform/src/typing.rs` (what watches and writes).
  A browser, the first time it is asked, answers for the whole window and says it is no password: only the answer of a field for typing counts; it is asked again
  for up to a second and, without an answer, nothing is written (`hidden`, `secret`, `meant`). Separate test: `a_browser_says_what_its_fields_are` (`ZL_BROWSER` is the path of the browser).
- **Arranging windows.** `>` in Start (half, third, centre, another screen, always on top) and Win+Alt with arrows, 1 to 5, C, Enter, Backspace, N and P. The shortcuts come
  **switched off**: Settings > Shortcuts. `wins::arrange`, `keys::arranging`, `search::spots`.
- **Units and bases** in the search: `10 km in miles`, `255 in hex`. `core/src/units.rs`.
- **Ctrl+K** opens every action of the selected result (`all_actions` in `input.rs`; `Menu::File` and `Menu::Found` in `views/menu.rs`).
- **Walking through folders:** with a path typed (`C:\`, `~\`, `%TEMP%\`), Tab or → goes in and Backspace goes up (`go_into` and `go_out` in `input.rs`).

F4d, asked for by the user with screenshots:
- The user still has to confirm the background icons in the real shell: the test copy does not receive them. The rest was tested in the copy.
- **Panels that closed by themselves.** On a click, or when what lay under the pointer changed, the panel believed that the pointer had left. Fixed in
  `app.rs` (`clicked`, `Tick::Unhover`) and `input.rs` (`just_used`, `rehover`). It also happened in the recycle bin and the background icons.
- **Lyrics in the style of Spicy Lyrics** (it is AGPL: ideas, no code). They advance word by word, what is far away is blurred, a held word glows, dots
  in the silences, and a background with the colours of the cover. The wheel holds them for 4 s, and they return with the next verse. Still **switched off** by default (`feeds.lyrics`).
- **Start with the design of the clipboard.** Eight categories (Ctrl+Tab), a grouped list with a preview, a grid for pictures and videos.
- **Own colours** in Appearance, below Accent: hue, saturation and lightness, a typed code (`#1ac`) or one taken from the screen. Up to 10; a right click removes one.
  A picked colour is used as it is, with "Colour everything" too.

F4c, asked for by the user with a video and the repository https://github.com/AshbornXS/yasbelestia ("all three groups"):
- **Wallpaper Engine.** Colours come from the wallpaper that is on screen. The strip in Start (its command `wallpaper`) shows its wallpapers, with favourites (`search.liked`) and "Random"; another command sets any of them.
- **Top panel.** Weather tab; synced lyrics in Music (`feeds.lyrics`, **switched off**: Settings > Weather and accounts > Music, or the button in
  the tab); Performance with names, clock speed, memory of the graphics card, disks and network; Overview with "Coming up", where events are added ("dinner 21:30").
- **Right edge.** Keep awake, Microphone, Recycle bin (asks first) and Updates from winget and Scoop (`feeds.programs`). Focus in rounds with breaks
  (`home.focus_rounds`, `home.focus_break`). Notes tab next to To do (`home.jots`, `notes.json`).
- Seen live in the test copy, changing the wallpaper included (scene, video and web). Emptying the bin and installing an update were left untested on purpose.
  Missing: several monitors, another scale.

F4b, asked for by the user with a video ("yes, with the bar at the bottom"):
- **Colours.** The whole shell takes the tones of the wallpaper (`look.whole`, "Colour everything").
- **Top panel with tabs** Overview, Music and Performance, which changes its size. In Music, 48 rays follow the sound around the cover, and there is
  room for a picture or a GIF of the user's (`look.mascot`). Performance shows the graphics card with its temperature, without special rights.
- **Start as a list** (`search.list`), narrow and in the middle; it grows and shrinks. `>` gives the commands and, among them, the strip of wallpapers, which tries the colours
  on the way; Esc goes back to the previous ones. `look.pictures` is the folder with wallpapers.
- **Small panels at the right edge** (`frame.small`): power (darkens the screen), volume and notices.
- To go back to the earlier style: switch off `look.whole`, `search.list` and `frame.small`. The panel with tabs replaced the earlier one and has no option.
- Seen in a test copy, with screenshots and films. Missing: several monitors, another scale, brightness at the edge, a GIF from the internet (one made here,
  transparent, was tried) and daily use. The glass is as it was; in the video the panels are solid (a command in `>` changes it).

F4: Start and the quick search find any file or folder, hidden ones too; "AppData" gives the user's own first. First what is
the user's, then what belongs to programs, then Windows; an exact name goes before everything. Options: "On the whole computer" and, on each folder
found, "Do not search here". Measurements in PLAN. Missing: a PC with several drives, and drives without NTFS.

F3: at the top, the dashboard (clock, weather, calendar, music, performance); on the right, notifications and quick settings; Start and the others
come out of the united bar. They open by pointing at the edge, with a click, by pulling, or with Win+W and Win+N, and close when pushed back. All of it can be switched off
in Settings > Bar and > Shortcuts. Tried in films of a test copy: the three shapes, bar at the top, no frame, hidden bar, light
theme, solid glass, floating panels. In real mode, with simulated keys and pointer: Win+W, Win+N, Esc and pointing at the top edge.
Missing: several monitors, another scale and the animations of Windows switched off.

Real mode (without `--try`) was tried on the user's PC: it hides the Windows taskbar and reserves all four sides. With the pointer at the bottom
the Windows taskbar does not come out, and the Windows key and Alt+Tab open ours.
Missing: several monitors, another scale, hiding "When in the way", and Permanent mode. The latter was switched on and off once on 2026-12-30:
the registry was left as it should be, and `C:\Program Files\Zerolestia` and the task "Zerolestia rollback" remain, unused.

- What it is, and the user's decisions: `docs/SPEC.md`. Phases, measurements and technical decisions: `docs/PLAN.md`.
- Engine: `docs/DESIGN.md` (from Smooth, still true).

## What changed from Smooth
- `tools/rebrand.sh`: renames everything Windows sees (exe, data, mutex, classes, registry). The crates are still called `smooth-*`.
- `crates/compose/src/fluid.rs`: the outline of the frame (`Border`, `Skin`, `Side`). In the same file, `Fluid`, together with `crates/compose/examples/frame.rs`, is the prototype of F1: the shell no longer uses them.
- `crates/compose/src/frame.rs`: the frame at rest, solid or glass, with the side of the bar that sinks. `glass.rs`: `bare` (an island without glass of its own).
- `crates/compose/src/seam.rs`: the joint of a panel with the frame (`Seam`, `Joint`). `glass.rs`: `join`, `flow_in`, `flow_out`. `thumbs.rs`: `within` (cut) and `slide`.
- `crates/shell/src/layout.rs`: measures of each shape (`united`, `rim`, `margin`, `border`, `depths`). `overlay.rs`: `Stand`, `border`, `frame_anew`.
- `crates/shell/src/overlay.rs`: `dock` (which side each panel comes out of), `brims` and `brim` (parts of the frame that open), `pull`. `Panel.aside`: page of the right panel. `input.rs`: `on_brim`, `Grab::Brim`, `Grab::Push`. `app.rs`: `open_at`, `open_brim`.
- `crates/shell/src/views/dash.rs`: the dashboard. `views/quick.rs`: `aside`. `platform/src/keys.rs`: `Key::Dash` (Win+W). `[frame]`: `hover`, `drag`, `key`.
- `crates/core/src/config.rs`: `bar.shape` (`united`, `pills`, `islands`) and `[frame]` (`on`, `width`, `radius`). `platform/taskbar.rs`: `Strip` reserves all four sides.
- `crates/core/src/config.rs`: `Zone`, `bar.left`, `bar.right`, `put`, `shift`, `zone`. `bar.order` is still the order of them all. `core/src/layout.rs`: `zones` (three rows) and `zone_at` (which one takes what is dragged).
- `crates/compose/src/painter.rs`: `shape`, `within`. `crates/files/build.rs` and `crates/tasks/build.rs`: a manifest so that their tests start.
- `crates/platform/src/names.rs`: the list of names of all drives (`files.idx`), what changed (`files.new`), the NTFS journal without special rights, and the search. `files.rs` keeps typed paths and the index of Windows (only if our list is missing or the earlier mode was chosen). `[search]`: `everywhere`, `skip`. `app.rs`: `Tick::Names`, `names`.
- F4b: `shapes/src/color.rs` (`Palette::whole`), `platform/src/{audio,gpu,image}.rs` (`fine`, `Watch`, `moving`), `compose/src/parts.rs` (`Halo`, `Flip`), `shell/src/views/{dash,start,edge}.rs`,
  `shell/src/search.rs` (`commands`, `walls`), `overlay.rs` (slots `note` and `gauge`, `scrim`). The numbering in `uia.rs` changed: the bar begins at 5.
- F4c: `core/src/{engine,lyrics,updates}.rs` (read text, with tests), `platform/src/{engine,hard,updates}.rs` (Wallpaper Engine; clock speed, graphics card and disks; winget and Scoop),
  `power::stay_awake`, `files::empty_bin`. In the shell: `views/{dash,quick,home,menu}.rs`, `state.rs` (`Timer`, `Programs`, `coming`, `singing`), `surface.rs` (`Body::follow`, the compositor slides the lyrics).
- F4d: `core/src/lyrics.rs` (words with their moment), `core/src/class.rs` (categories), `core/src/config.rs` (`Look::colours`, `take`), `compose/src/verses.rs` and `shell/src/sheet.rs`
  (lyrics: drawing and lines), `platform/src/{names,files}.rs` (`find` by category, `facts`), `shell/src/views/{start,find,settings}.rs` and `state.rs` (`paint`, `worn`, `written`).
- F5: `core/src/{snippets,units}.rs`, `platform/src/typing.rs`; `Config::snippets` and `General::arrange_keys`; page `Page::Snippets`.
- Removed: `install::renamed*` and `WAS` (they took over the data of the old Smooth). `updates` is `false` by default. Version 0.1.0.

## Commands
- `cargo build -p smooth-shell --profile fast` and `target\fast\zerolestia.exe --try` (does not hide the taskbar or take keys).
- Real mode: the same exe without `--try`, started by the user or from their terminal (what the Claude app writes to HKCU may stay in a private copy). `--quit` ends it and gives everything back; `--restore` recovers the taskbar if something went wrong.
- `cargo run --release -p smooth-compose --example frame` (touch the middle of the top edge; `--auto`, `--hold`, `--rest`, `--seconds N`).
- `tools\frame-cost.ps1`: measures the prototype, `dwm.exe` included.
- `tools\shell-cost.ps1`: measures the shell and `dwm.exe` with and without the frame.
- If a shell runs from `target\fast`, that folder is locked: build with `CARGO_TARGET_DIR=target/lab`.
- `zerolestia.exe --render dash out.png en`: draws a view with made-up data and says which text does not fit.
- Tests: `cargo test --workspace`. With F6: shell 102, core 148 and 5, platform 111 (and 10 that are asked for separately, three of them from F5: `a_real_window…`, `asking_about…` and `a_browser_says…`), compose 18, shapes 6, motion 7, files 719, picker 6, common 390 and more in separate files, all fine. In tasks, 225 pass and one fails because of the disk counters that are switched off on this PC (PLAN, Known problems).
- Scripts that are not in git: `target\f5.ps1` (folders, Ctrl+K, `!`, `>`, units), `target\snip.ps1` (adding and removing a snippet), `target\check-real.ps1 -Seconds n` and `target\threads.ps1 -Id pid -Rounds n` (what the real shell uses, by thread, and whether somebody is at the PC).

## Careful
- The user also has Smooth Desktop. Do not touch `%LOCALAPPDATA%\Smooth Desktop`. To test with separate data: `ZEROLESTIA_HOME`.
- Do not run Zerolestia without `--try` while Smooth is open: both replace the same taskbar.
- A `--try` copy controls the real sound, brightness and notifications: do not click those buttons in tests.
- Always measure `dwm.exe` too: the process itself may say 0 % while the cost is there.
- A test copy (`ZEROLESTIA_TEST=1`) never asks for lyrics online: it reads `lyrics.json` from its folder.
- There is no Python on the machine.

## Next step
1. A week of daily use (until 2027-01-06): look at `runs.txt` in the data folder. What to look for is an ending without a reason, or memory that does not come back below 60 MB
   (with F4c it reached 83 MB; PLAN, Known problems).
2. If it goes well: publish 0.1.0 for download (`CONTRIBUTING.md`, Making a release) and switch auto-update on.
3. F7, vertical bar, only when the user asks for it.
