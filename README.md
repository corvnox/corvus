# corvus

Additional Corvnox terminal session manager app (separate from `window`). It
launches and manages Corvnox terminal sessions — local folders, configured
shell profiles and SSH connections — with a minimalist sidebar, top-level
workspace tabs, per-workspace terminal tabs and free split panes.

Linux is implemented first with winit + wgpu, reusing `window`'s GPU presenter,
canvas/font kit and `SessionBridge`, plus `corvnox-render`, `corvnox-kernel`,
`corvnox-input`, `corvnox-graphics`, `corvnox-ssh`, `fonts`, `corvnox-session`
and `corvnox-types`.

## Layout (RFMT)

- `src/model/` — workspaces containing terminal tabs, free split tree with
  draggable ratios, sidebar model, pane specs, terminal tab widget contract/
  actions, context menus, palette catalog, shell profiles and sanitization.
- `src/config/` — validated TOML schema (separate config file).
- `src/state/` — separate persisted state codec (workspaces/terminal tabs/
  splits/sessions/folders, v2 with v1 migration), bounded read, atomic `0600`
  write, safe corruption handling.
- `src/theme/` — Berlin default plus London/Dracula/Solarized presets and
  optional token overrides.
- `src/ssh/` — profile store (load/save/duplicate/delete), strict invocation
  preview via `corvnox-ssh`, helper detection and panel fallback.
- `src/terminal/` — spawn (local/profile/SSH), pane runtime, rendering, metrics,
  graphics store/layers for protocol images, cursor animation options and
  bounded scrollback export.
- `src/ui/` — chrome paint model, palette, fonts, hit map and paint routines
  for sidebar, tabs, pane borders/dividers, modals, palette and context menus.
- `src/app/` — state, actions, input routing, modal logic, persistence, smoke
  verification and view building.
- `src/host/` — winit event loop, wgpu presenter wiring and frame presentation.
- `packaging/` — Linux desktop entry and icon.

## Features

- Hierarchical sidebar: collapsible WORKSPACES tree with chevron, accent dot,
  terminal/pane counts, attention/progress, nested terminal rows (kind/
  profile/cwd/status/pin), empty workspace "+ Nueva terminal" row, quick
  actions, search across workspaces/terminals with auto-expand, keyboard tree
  navigation, inline rename (F2/double click), resizable width and collapse
  state persisted; collapsible Favorites, SSH, Profiles and Recent sections;
  right-click context menus; "Gestionar SSH" button opening the SSH modal.
- SSH manager: add/edit/duplicate/delete/connect with strict argv preview,
  `StrictHostKeyChecking=yes`, no password/key storage, and confirmation before
  connecting (unless disabled in config); restored SSH panes stay pending and
  never auto-connect.
- Top **workspace** tab bar: named workspaces with accent dot, subtle selected
  surface and compact 2px underline, close button, new-workspace button and
  context menu (rename/close workspace); each workspace owns its own terminal
  tabs and active layout.
- Secondary **terminal tab strip** inside the active workspace fed by the
  Corvnox terminal tab widget snapshot (title, accent, cwd, kind/profile,
  status, attention, progress, pin, pane count) with select, close, rename,
  pin, detach and pane actions.
- Free recursive split tree (no fixed grid, configurable `max_panes`), draggable
  dividers with minimum pane clamps, per-tab zoom and pane focus/cycling.
- Minimalist Berlin dark grey borders/dividers by default (1px pane border,
  centered slim divider line), fully token-configurable via the grouped live
  theme panel (39 surface/text/border/state tokens, presets, save/reset),
  hover/pressed/focus/drop states, divider hover/active colors + visual
  width/radius, solid/gradient background mode, WCAG AA contrast tests.
- Drag and drop: reorder workspaces and terminal tabs, move tabs across
  workspaces or into split edges preserving pane/PTY, sidebar folder/SSH/
  profile drops (SSH opens pending, never auto-connects), OS path drops to
  sidebar favorite / workspace tab / quoted-paste confirmation, drop overlay
  and Esc cancel. Configurable `[shortcuts]` chords with conflict validation,
  persisted logical window size and platform path/modifier adapter.
- Separate XDG config and state files; state is restored at startup when
  enabled; workspaces/terminal tabs restore and SSH tabs wait for explicit
  confirmation (legacy v1 state migrates into one workspace).
- Terminal images rendered natively in panes: Kitty graphics, Sixel and iTerm2
  inline images via bounded `corvnox-graphics` stores, placements and renderer
  image layers (Kitty query replies forwarded back to the PTY).
- Command palette and shortcuts, notices, bounded scrollback export.

## Configuration and state

- Config: `$XDG_CONFIG_HOME/corvnox/corvus/config.toml` (or
  `~/.config/corvnox/corvus/config.toml`), `--config <path>` or `CORVUS_CONFIG`.
- State: `$XDG_STATE_HOME/corvnox/corvus/state.toml` (or
  `~/.local/state/corvnox/corvus/state.toml`), `--state <path>` or
  `CORVUS_STATE`. Atomic `0600`, bounded (256 KiB), no secrets; state v2 also
  stores sidebar width, collapsed workspaces and logical window size.
- SSH profiles: `~/.config/corvnox/ssh/*.toml` (or `CORVNOX_SSH_CONFIG`); the
  SSH executable honours `CORVNOX_SSH_BIN`.
- Terminal cursor/theme preferences remain in the terminal's own config;
  Corvus keeps its own chrome/theme/cursor render options separate.

```toml
schema = 1
[ui]
sidebar_width = 240
tab_bar_height = 38       # top workspace tab bar
terminal_tab_height = 32  # per-workspace terminal tab strip
border_width = 1
divider_width = 4
[layout]
max_panes = 32
min_pane_px = 80
divider_hit_px = 6
[theme]
preset = "berlin"      # berlin | london | dracula | solarized-dark
# border = "#333333"   # optional token overrides
opacity = 1.0
radius = 8
background_mode = "solid"  # solid | gradient
divider_visual_width = 1
divider_radius = 0
[ssh]
enabled = true
require_confirmation = true
[shortcuts]
new_workspace = "Ctrl+Shift+N"
new_tab = "Ctrl+Shift+T"
palette = "Ctrl+Shift+P"
# empty string disables a binding; chords are validated for conflicts
[cursor]
style = "compress"     # compress | blink | steady | expand
blink = true
blink_period_ms = 1000
[restore]
enabled = true

[[profiles]]
name = "Work"
program = "/usr/bin/zsh"
args = ["-l"]
```

## Shortcuts

`Ctrl+Shift+N` new workspace · `Ctrl+Alt+Tab` / `Ctrl+Alt+Shift+Tab` cycle
workspaces · `Ctrl+Shift+T` new terminal tab · `Ctrl+Shift+W` close terminal
tab · `Ctrl+Shift+D` split right ·
`Ctrl+Shift+E` split down · `Ctrl+Shift+X` close pane · `Ctrl+Shift+B` sidebar ·
`Ctrl+Shift+R` theme panel · `Ctrl+Shift+P` command palette · `Ctrl+Tab` /
`Ctrl+Shift+Tab` tab cycle · `Ctrl+Shift+[` / `]` pane cycle · `F2` rename tab ·
`F6` zoom pane · `Ctrl+Shift+Q` quit.

## Build, test and smoke

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
WAYLAND_DISPLAY=wayland-1 ./target/release/corvus --smoke
# expected: CORVUS_SMOKE_OK frames=2 workspaces=2 tabs=2 panes=2 surfaces=2 sidebar_px=... tab_px=... term_tab_px=... divider_px=...
```

`--smoke` creates a real winit window + wgpu presenter, spawns real `/bin/sh`
Corvnox panes, paints the chrome canvas and terminal surfaces, and fails if
sidebar, workspaces, terminal tabs, dividers, pane borders or surfaces are not
painted.

Tests cover split/geometry/drag clamps, sidebar/config/state security, theme
resolution, SSH profile store and strict argv preview, real PTY session pumps,
session daemon IPC roundtrip, fake `ssh` execution via `CORVNOX_SSH_BIN`, and
real painted smoke verification.

## Linux packaging

`packaging/corvus.desktop` and `packaging/corvus.svg` provide the desktop
entry and icon. Install the release binary as `corvus` on `PATH`.

## Limitations

- Linux only in this phase.
- Tab detach currently persists state and closes the tab; full daemon-backed
  live mirror reattach is a next step (the session daemon IPC roundtrip is
  covered by tests).
- No password/key storage, host-key auto-accept or askpass helper.
- Windows/macOS host material/decorations (Mica/Acrylic, vibrancy) are not yet
  implemented; shared model/tokens/paint and platform path/modifier adapter
  are in place for Linux-first parity.

## License

GPL-3.0-or-later (`LICENSE`, `NOTICE`). SPDX headers on every source file.
