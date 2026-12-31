<img src="docs/images/icon.png" width="96" alt="">

# Zerolestia

A desktop shell for Windows 11, written in Rust: a frame around the screen, out of which the bar, Start and the panels flow
like a liquid. It replaces [ZeroBar](https://github.com/6402770-sys/ZeroBar) and
[ZeroStart](https://github.com/6402770-sys/ZeroStart) with a single program that needs less memory and less processor time.

![The top panel: weather, calendar, upcoming events and music](docs/images/panel.webp)

![Start, while searching](docs/images/start.webp)

![The colour settings](docs/images/settings.webp)

**It is being tested.** It works and is in daily use on one PC, but there is no download yet: for now it has to be
[built](#building).

## What it does

- **A frame around the whole screen.** The bar is its lower side. The bar can also be made of pills or islands, or go without
  a frame.
- **Panels at the edges.** At the top, clock, weather, calendar, music and performance; on the right, notifications, quick
  settings, notes and a timer. They open by pointing at the edge, by pulling it, or from the keyboard.
- **A Start that finds any file or folder** on the PC, hidden ones too, sorted by category.
- **Snippets, clipboard history, arranging windows from the keyboard, calculations and units**, all in the same search.
- **Colours taken from the wallpaper**, or picked by you.
- **Its own file explorer and task manager**, both optional.
- 16 languages. In several of them some texts are still in English.

At rest it uses between 30 and 55 MB of memory and about 0.02 % of the processor ([measurements](docs/PLAN.md)).

No account and no tracking: what it stores stays in `%LOCALAPPDATA%\Zerolestia`. Whatever goes online (weather, song lyrics,
updates) can be switched off.

## Installing

`zerolestia.exe` is a single file that installs itself, without administrator rights: open it, and leave **Install on this
computer** switched on in the last page of the welcome. `zerolestia.exe --install` does the same.

It goes to `%LOCALAPPDATA%\Programs\Zerolestia`, with a shortcut in Start. Remove it from **Installed apps**.

To try it without installing anything or hiding the Windows taskbar: `zerolestia.exe --try`.

**If something goes wrong**, `zerolestia.exe --restore` brings the Windows taskbar back. It also comes back by itself when the
program ends.

## Building

[Rust](https://rustup.rs) and the Visual Studio C++ build tools are all that is needed.

```powershell
cargo build -p smooth-shell --release
```

```powershell
target\release\zerolestia.exe --try
```

More in [CONTRIBUTING.md](CONTRIBUTING.md). What it is and what is missing: [docs/SPEC.md](docs/SPEC.md) and
[docs/PLAN.md](docs/PLAN.md).

## Licence and credits

Free software under the [GNU GPL, version 3](LICENSE).

Zerolestia is a version, modified since December 2026, of [Smooth Desktop](https://github.com/laroping/smooth-desktop), which
in turn comes from [Smooth](https://github.com/fursonek/smooth), by fursonek and contributors (GPL-3.0). The file explorer, the
task manager and what they share come from [WinRust](https://github.com/HuhDept/WinRust), © 2026 Lemxy, MIT or Apache-2.0
([licenses/winrust](licenses/winrust)), also modified. The frame and the flowing panels are inspired by
[Caelestia-shell](https://github.com/caelestia-dots/shell) (GPL-3.0) and were written anew for Windows. Some ideas come from
[yasbelestia](https://github.com/AshbornXS/yasbelestia) and [Spicy Lyrics](https://github.com/spikerko/spicy-lyrics), without
using their code.

The crates `motion`, `shapes` and `compose` may be used under MIT or Apache-2.0. Weather data from
[Open-Meteo](https://open-meteo.com), CC BY 4.0. Lyrics from [LRCLIB](https://lrclib.net), if switched on.

An independent project, not connected with Smooth, Smooth Desktop, WinRust, Caelestia or Microsoft.
