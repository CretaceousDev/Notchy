# Notchy

A Notchly-style pill for the top of your Windows screen.

- Collapsed: small black pill with a play-state dot, track title and clock.
- Hover: expands into a panel with title/artist, prev / play-pause / next, and clock.
- Move the mouse away and it collapses again. Click `x` in the expanded panel to quit.

## Build
Install Rust (https://rustup.rs), then:

    cargo build --release

The exe lands in `target\release\notchy.exe`.
Put a shortcut to it in `shell:startup` to launch at login.

## Notes
- Primary monitor only. Media info comes from Windows' media session API,
  so any app that shows up in the Windows volume flyout works.
- The default font has no CJK/emoji glyphs; such titles will show boxes.

## Running without admin rights
The exe is portable: copy `notchy.exe` anywhere (even a USB stick) and double-click it.
No installer, no admin, no registry changes.

To get the exe without installing build tools, push this folder to a GitHub repo.
The Actions tab > "Build Windows exe" > Run workflow, then download the `notchy` artifact.

Autostart without admin: press Win+R, type `shell:startup`, and drop a shortcut to notchy.exe there.
Stop it: expand the pill and click `x` (or end `notchy.exe` in Task Manager).
