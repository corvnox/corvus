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
- `src/platform/` — OS paths, primary modifier, reduced transparency and material/capability matrix.
- `src/host/` — winit event loop, wgpu presenter wiring and frame presentation.
- `packaging/` — Linux desktop entry and icon.

## Features

- Typography/icons: medium/strong weights on active tabs/workspaces/rows,
  tabular counters, own vector icon set (no emoji/improvised shapes), full
  hover/pressed/selected/focused/disabled/attention states and >=24x24 targets.
- Hierarchical sidebar: collapsible WORKSPACES tree with animated chevron
  (reduced-motion aware), tree guides, accent/icon, terminal/pane counts,
  attention/progress, nested terminal rows (kind/profile/cwd/status/pin),
  empty workspace "+ New terminal" row, compact header actions, thin own
  scrollbar with wheel scrolling, configurable `ui.density` (comfortable/
  compact), search with auto-expand, keyboard tree navigation, inline rename
  (F2/double click), resizable persisted width and workspace accents; collapsible
  Favorites, SSH, Profiles and Recent sections; localized context menus.
- i18n: all visible UI text comes from EN/ES catalog keys (English default via
  `language = "en"`, `"es"` and explicit `"auto"`, fallback to EN); catalogs are
  parity-tested and new languages add catalog files without UI refactors.
- Workspace bar and terminal tab strip: horizontal overflow with wheel/trackpad
  scroll, edge fades and active visibility; weighted titles, attention/pin/
  progress/pane-count badges, close targets; status bar shows active workspace/
  tab, cwd, panes/zoom, preset and SSH helper with clean truncation.
- Motion 120-160 ms ease-out only on transform/opacity (hover, chevron, overlays,
  drag ghost, toasts), no loops/first-paint animation, reduced motion honored.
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
- Minimalist Berlin surfaces with rounded floating pane **islands** by default
  (configurable `ui.pane_islands`, `ui.pane_gap`, `ui.pane_radius`), soft rounded
  divider pill handles and masked rounded pane corners; flat mode remains available
  (`pane_islands = false`) with 1px pane border,
  centered slim divider line), fully token-configurable via the theme panel 2.0
  (39 surface/text/border/state tokens, live preview mockup, inline WCAG
  contrast, preset swatches Berlin/London/Dracula/Solarized Dark/Nord/Paper,
  collapsible groups, numeric opacity/radius/divider controls, bounded TOML
  import/export, save/revert/reset); hover/pressed/focus/drop states, divider
  hover/active colors + visual width/radius, solid/gradient background,
  `theme.high_contrast` opaque fallback and WCAG AA contrast tests.
- Drag and drop: reorder workspaces and terminal tabs, move tabs across
  workspaces or into split edges preserving pane/PTY, sidebar folder/SSH/
  profile drops (SSH opens pending, never auto-connects), OS path drops to
  sidebar favorite / workspace tab / quoted-paste confirmation, insertion lines,
  drop zones, ghost, overlay and Esc cancel. Configurable `[shortcuts]` chords
  with conflict validation, persisted logical window size.
- Clipboard paste (`Ctrl+Shift+V`, configurable) reads bounded text and asks for
  explicit confirmation before pasting into the active pane.
- Saved layouts per workspace (tabs, split trees, ratios, pane specs): save/
  restore/delete via context prompts, validated and persisted in state; restored
  SSH panes stay pending.
- Accessibility: semantic tree roles (Tree/TreeItem expanded/selected, TabList/
  Tab/TabPanel, Terminal, Dialog, Menu, buttons, status) with localized names,
  full keyboard traversal (tree, palette, context, modals, inline rename), focus
  trap/restore across overlays, high-contrast/reduced-motion/reduced-transparency
  support and >=24x24 targets.
- Platform boundary (`src/platform/`): XDG/AppData/Application Support paths,
  Ctrl/Cmd primary modifier mapping, reduced transparency and a Linux/Windows/
  macOS material/capability matrix (Mica/Acrylic, vibrancy, DPI, system fonts,
  snap/traffic-light safe areas, native DnD/clipboard intent) with solid fallback.
- Separate XDG config and state files; state is restored at startup when
  enabled; workspaces/terminal tabs restore and SSH tabs wait for explicit
  confirmation (legacy v1 state migrates into one workspace).
- Terminal images rendered natively in panes: Kitty graphics, Sixel and iTerm2
  inline images via bounded `corvnox-graphics` stores, placements and renderer
  image layers (Kitty query replies forwarded back to the PTY).
- Redesigned calm graphite-slate Berlin theme (soft blue accent, 1 px hairlines,
  elevated islands, compact typography), hamburger sidebar toggle, top-bar search
  capsule as the single search (sidebar search removed), compact icon toolbar and
  window-style command palette (620 px panel, recessed search, 32 px rows,
  centered accent-tinted selection, right-aligned chords).
- Navigation: fuzzy command palette (stable scoring, match highlight, sections,
  persisted bounded recents, contextual disabled reasons, visible chords) and
  global quick-open (`Ctrl+P`) across workspaces, tabs, SSH, profiles, folders,
  layouts, commands and bounded active-workspace files/folders.
- Terminal text layer: mouse selection + double-click word + copy, keyboard copy
  mode (`window::workspace::copy_mode`), scrollback search overlay
  (`window::ui::search`), pane scrollbar, complete pane context menu, clipboard
  caps and paste risk confirmation.
- Files and preview: editor-style overlay with rounded tree/preview islands,
  canonical-root lazy tree (dirs first, configurable hidden, depth/entry limits,
  symlink/escape rejection), breadcrumb header, numbered monospace preview with
  bounded lexical colors, explicit click/Enter mechanics and compact actions;
  new-terminal launcher, native dialog adapter + in-app fallback, confirmed open.
- Settings and keymap: live general settings panel (language, `[ui]`, `[font]`,
  `[cursor]`, `[motion]`, `[restore]`, `[layout]`, `[ssh]`, `[files]`, theme
  access) with save/revert/reset; keymap editor editing `[shortcuts]` with chord
  capture, conflict validation and per-action reset, synced with `config.toml`.
- Themes: own TOML format, 39 human-labelled tokens with quick color picker,
  16-color ANSI palette, `mode = dark|light|auto` with dark/light presets, OS
  appearance hot re-evaluation and deterministic dark fallback; inline contrast
  for text, indicators and ANSI.
- Microinteraction: tooltips after 300 ms (disabled with reduced motion), full
  hover/pressed/focused/disabled states, focus rings on bars/sidebar/overlays and
  sanitized truncation tooltips.
- Session: welcome/first-run overlay with actions, recents, cheatsheet and SSH
  helper guidance; window position/size restore; reopen closed tab/workspace;
  visual layout manager; detached sessions over daemon IPC with explicit
  interactive `corvnox-session attach --follow --input`.
- Platform: fullscreen/zen mode, native decorations on Linux, safe Windows/macOS
  host adapters (titlebar theme, DPI, Segoe/SF fonts, Cmd), DPI 100-200% matrix,
  high-contrast signal, host a11y bridge contract with safe fallback.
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
language = "en"           # en | es | auto (auto opt-in; fallback always EN)
[ui]
sidebar_width = 240
tab_bar_height = 38       # top workspace tab bar
terminal_tab_height = 32  # per-workspace terminal tab strip
border_width = 1
divider_width = 4
density = "comfortable"   # comfortable | compact
pane_islands = true        # rounded floating pane islands (false = flat panes)
pane_gap = 8               # gap between islands in logical px
pane_radius = 12           # island corner radius in logical px
[layout]
max_panes = 32
min_pane_px = 80
divider_hit_px = 6
[theme]
preset = "berlin"      # graphite-slate + soft blue accent (default)
# mode = "auto"        # dark | light | auto (auto follows OS appearance)
# light_preset = "paper"
# dark_preset = "berlin"
# [theme.ansi]         # optional 0..15 ANSI overrides
# 1 = "#cc5555"
# border = "#333333"   # optional token overrides
opacity = 1.0
radius = 8
background_mode = "solid"  # solid | gradient
divider_visual_width = 1
divider_radius = 0
high_contrast = false
[ssh]
enabled = true
require_confirmation = true
[files]
show_hidden = false
max_depth = 16
max_entries = 2000
preview_max_bytes = 65536
preview_max_lines = 400
[shortcuts]
new_workspace = "Ctrl+Shift+N"
new_tab = "Ctrl+Shift+T"
palette = "Ctrl+Shift+P"
quick_open = "Ctrl+P"
launcher = "Ctrl+Shift+A"
files = "Ctrl+Shift+O"
search = "Ctrl+Shift+F"
copy_selection = "Ctrl+Shift+C"
copy_mode = "Ctrl+Shift+Space"
settings = "Ctrl+Shift+,"
welcome = "F1"
fullscreen = "F11"
zen = "Ctrl+Shift+Z"
paste_clipboard = "Ctrl+Shift+V"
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
tab · `Ctrl+Shift+D` split right · `Ctrl+Shift+E` split down · `Ctrl+Shift+X`
close pane · `Ctrl+Shift+B` sidebar · `Ctrl+Shift+R` theme panel ·
`Ctrl+Shift+P` command palette · `Ctrl+P` quick-open · `Ctrl+Shift+A` launcher ·
`Ctrl+Shift+O` workspace files · `Ctrl+Shift+F` scrollback search ·
`Ctrl+Shift+C` copy selection · `Ctrl+Shift+Space` copy mode ·
`Ctrl+Shift+,` settings · `F1` welcome · `F11` fullscreen · `Ctrl+Shift+Z` zen ·
`Ctrl+Shift+V` paste clipboard (confirmation) · `Ctrl+Tab` / `Ctrl+Shift+Tab`
tab cycle · `Ctrl+Shift+[` / `]` pane cycle · `F2` rename tab · `F6` zoom pane ·
`Ctrl+Shift+Q` quit. Every chord is editable in the keymap editor or config.toml.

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

Tests cover fuzzy/quick-open, text selection/search/copy mode, file tree/preview
security, picker fakes, settings/keymap, ANSI/auto themes, tooltips/focus,
welcome/layouts/reopen/detached daemon, DPI matrix, a11y bridge, plus split/geometry/drag clamps, sidebar/config/state security, theme
resolution/exchange/contrast, i18n catalog parity and no hardcoded UI literals,
platform material matrix, overflow/scroll, a11y roles/targets, keyboard-only
flows, theme panel import/export, saved layouts, clipboard paste, SSH profile
store and strict argv preview, real PTY session pumps, session daemon IPC
roundtrip, fake `ssh` execution via `CORVNOX_SSH_BIN`, and real painted smoke.

## Linux packaging

`packaging/corvus.desktop` and `packaging/corvus.svg` provide the desktop
entry and icon. Install the release binary as `corvus` on `PATH`.

## Limitations

- Linux is the implemented host; Windows/macOS hosts reuse the same model,
  tokens and paint with mockable platform path/modifier/material contracts and
  safe solid fallbacks (native Mica/Acrylic/vibrancy FFI stays host-side).
- Tab detach persists state and closes the tab; detached daemon sessions are
  listed over IPC and reattached explicitly via
  `corvnox-session attach --follow --input` (no auto-reattach; clear degradation
  when the daemon is absent).
- Native OS CSD/materials, AT-SPI/UIA/NSAccessibility FFI and third-party theme
  importers remain documented host-side seams with safe solid/titlebar/a11y
  fallbacks (no new dependencies in UI 3)
- File preview renders bounded UTF-8 text or binary metadata; image preview and
  PDF/office editors are intentionally outside UI 3.
- No password/key storage, host-key auto-accept or askpass helper.
- Optional background image is not shipped; solid/gradient backgrounds remain
  token-driven with reduced-transparency fallback.

## License

GPL-3.0-or-later (`LICENSE`, `NOTICE`). SPDX headers on every source file.
