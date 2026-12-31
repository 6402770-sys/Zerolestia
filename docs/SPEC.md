# Zerolestia: what it is

A desktop shell for Windows 11, in Rust, that replaces ZeroBar and ZeroStart with a single program.
It runs on the engine of Smooth Desktop and takes its shape and interaction from Caelestia-shell.

## The user's decisions (2026-12-30)

| Topic | Decision |
|---|---|
| Base | A fork of Smooth Desktop. Licence GPL-3.0 |
| Frame | Around the whole screen, with a way to switch it off |
| Bar | At the bottom. A vertical one comes last, once there is a stable version |
| File explorer and task manager | Kept as they are |
| Search in Start | Has to find any file or folder on the PC, `AppData` too |
| Pills | Have to be optional: not everybody likes them |
| Features of ZeroBar and ZeroStart | Only the worthwhile ones, and at the end unless they fit in along the way |
| Likeness to Caelestia | As in the video the user showed, with the bar at the bottom |
| Ideas from yasbelestia | All three groups: Wallpaper Engine, a fuller top panel, and the right edge |
| Song lyrics | In the style of Spicy Lyrics |
| Design of Start | The same as the clipboard, with every kind of file, each in its category |
| Colours | Besides the ones that come with the program, those the user adds |
| From ZeroStart | Snippets that expand by themselves, arranging windows, units in the calculator, actions with Ctrl+K, and walking through folders from Start |
| Importing settings from ZeroStart, ZeroBar or Smooth | No |
| Icon | A sphere with a tide and a moon; no letter |
| Where it lives | A public repository on GitHub, all of it in English |
| Name | Zerolestia |

## What it looks like

- **Frame.** A thin band surrounds the screen, with rounded inner corners. The bar is the lower side of the frame.
- **Panels that flow.** A panel does not appear on top: it grows out of the edge, joined to it by curves, and goes back in.
- **Each edge has its subject.**

  | Edge | Panel |
  |---|---|
  | Top (the side opposite the bar) | Dashboard with four tabs: Overview (with upcoming events), Music (with lyrics, if switched on), Performance and Weather |
  | Bottom | Bar and launcher |
  | Right | Notifications, quick settings, volume and brightness, stay awake, microphone, recycle bin, updates, power |
  | Left | Free. The vertical bar will go here |

- **Colours come from the wallpaper**, in the whole shell and not only in what is highlighted. This can be switched off, or a colour picked instead. With Wallpaper Engine, from the wallpaper that is really on screen.
- **Start** has the design of the clipboard: categories at the top (All, Apps, Folders, Documents, Pictures, Videos, Audio, Others), results on the left and a preview on the right. `>` shows commands. The grid is still available.
- **Power, volume and notices** come out of the right edge, small. They can be shown in the bar again.
- **Panels open** by moving the mouse to the edge, dragging from it, or from the keyboard. Each way can be switched off.

## Shape of the bar

Three styles to choose from:

1. **United:** everything on the frame, with no islands and no pill. This is the default.
2. **Pills:** as in Smooth.
3. **Islands:** separate, straight groups, without the pill in the middle.

What the pill shows (music, timer, notices) has to be visible without it too.

## Searching the whole PC

Done in F4 ([names.rs](../crates/platform/src/names.rs)). How it works and what it costs: [PLAN.md](PLAN.md), "F4 without an administrator".

- All fixed drives are indexed, hidden and system folders included.
- Hidden things and those that belong to programs come **after** the user's own, unless the name matches exactly.
- A folder can be left out from its result ("Do not search here"), and Settings > Start and search goes back to the previous mode.
- The recycle bin is not searched and links are not followed.
- No administrator rights.

## Budget

Measured with the release build and a solid background on the user's PC (Ryzen 7 9800X3D, 2560×1440 at 180 Hz).

| | Goal | Reference |
|---|---|---|
| Private memory of the main process, at rest | ≤ 60 MB | Smooth: 57 MB. ZeroBar + ZeroStart: 145-155 MB |
| Processor at rest | ≤ 0.03 % | Smooth: ~0.016 %. ZeroBar: 0.025 %. With the counter of Windows; counting cycles gives more (PLAN, F4c) |
| What the frame adds | ≤ 3 MB, and 0 % at rest | |
| Own processor time while a panel opens or closes | none once the animation has started | |
| Searching the whole PC | first results in ≤ 100 ms | Measured: 8 to 41 ms |

## Rules

The five in [DESIGN.md](DESIGN.md) still hold. The first one matters most: the Windows taskbar can always come back.

Besides:

- Nothing Windows sees may coincide with an installed Smooth Desktop ([rebrand.sh](../tools/rebrand.sh)).
- A game or a video in full screen sees nothing of the frame.
- Whatever sends data about what the user does to the internet comes switched off (the lyrics). Nothing is deleted or installed without a question or a click.
- What is typed in other programs is neither stored nor logged, and snippets do nothing in passwords.
- With the animations of Windows switched off, panels appear at once.

## Out of scope

- Replacing the lock screen: Windows does not allow it.
- Automatic tiling of windows. In Caelestia, Hyprland does that, not the shell.
