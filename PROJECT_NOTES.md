# Souvenir — Project Knowledge Base & Developer Notes

Comprehensive engineering reference for **Souvenir (`souvenir`, v1.7.0)** — a client-side Rust native utility & render client for **Horizon** (Minecraft `26.3`).

---

## 1. Project Identity & Target Environment

| Property | Value |
|---|---|
| **Client / Mod Name** | **Souvenir** (renamed from *Horizon Suite* / `horizon_suite`) |
| **Mod ID** | `souvenir` (`horizon-mod.toml`: `id = "souvenir"`) |
| **Rust Crate Name** | `mod-souvenir` (`Cargo.toml`, Rust module name `mod_souvenir` in mixins) |
| **Version** | `1.7.0` |
| **Rust Edition / Toolchain** | `edition = "2024"` / Horizon-bundled Rust `1.99.1` (`aarch64-apple-darwin`) |
| **Side / Capabilities** | `side = "client"`, `capabilities = ["registries"]` |
| **Target Horizon Build** | Horizon Nightly `2026-11-22` (`f1bb66f353cf67f2aa4665293fc75c8d91186fc7`) |
| **Mixin Spec Hash** | `e59da9094f0c2fdda6c627fe9eff22dec6a906f0` |
| **Game / Mod API** | Minecraft `26.3` / Horizon Mod API `0.2` |
| **Active Source Dir** | `souvenir/` (repo root: `/Users/user/bardachok_local/horizon-sandbox`) |
| **Archived Mods** | `legacy/` (early standalone `freecam`, `autofish`, `xray`, `bridgingmod`) |

---

## 2. Runtime Files & Directory Map (macOS)

| Purpose | Path |
|---|---|
| **Installed Native Mod** | `~/Library/Application Support/horizon/horizon-native-mods/souvenir.hmod` |
| **Mod Enablement & Keybinds** | `~/Library/Application Support/horizon/horizon-mods.txt` (`mod.souvenir:true`, `key.souvenir.*`) |
| **Main Config (TOML)** | `~/Library/Application Support/horizon/config/souvenir.toml` |
| **Waypoints Database** | `~/Library/Application Support/horizon/config/souvenir/waypoints.toml` |
| **Rolling Waypoints Backup** | `~/Library/Application Support/horizon/config/souvenir/waypoints-backup.toml` |
| **Human-Readable Coords Backup** | `~/Library/Application Support/horizon/config/souvenir/coords-backup.txt` |
| **Timestamped Snapshots** | `~/Library/Application Support/horizon/config/souvenir/backups/waypoints-*.toml` & `coords-*.txt` |
| **Native Build Log** | `~/Library/Application Support/horizon-launcher/native/build.log` |
| **Horizon Native SDK Source** | `~/Library/Application Support/horizon-launcher/native/source/f1bb66f353cf67f2aa4665293fc75c8d91186fc7` |
| **Horizon Launcher Binary** | `/Applications/Horizon.app/Contents/MacOS/horizon-launcher` |

> **Safety rules**: Never modify `~/Library/Application Support/horizon/saves/` or `~/Library/Application Support/horizon/horizon-native-mods/elder/`.

---

## 3. Build, Test, Package & Install Workflow

### 3.1 Running Unit Tests (74 tests, 0 warnings)
`Cargo.toml` depends on `horizon-mod-api = { path = ".horizon/sdk/api/crates/horizon-mod-api" }`.
Therefore `.horizon/sdk/api` **must symlink to the SDK workspace root**, NOT directly to `crates/horizon-mod-api`.

```bash
cd /Users/user/bardachok_local/horizon-sandbox/souvenir
mkdir -p .horizon/sdk
ln -sfn "$HOME/Library/Application Support/horizon-launcher/native/source/f1bb66f353cf67f2aa4665293fc75c8d91186fc7" .horizon/sdk/api
cargo test --lib
STATUS=$?
rm -rf .horizon
exit $STATUS
```

> Always delete `.horizon/` afterwards and regenerate `Cargo.lock` with `native-lock` before zipping `.hmod` (because `cargo test` writes workspace-relative path entries into `Cargo.lock`).

### 3.2 Packaging & Building for Horizon

```bash
cd /Users/user/bardachok_local/horizon-sandbox/souvenir

# 1. Regenerate clean Cargo.lock for Horizon's native mod builder
/Applications/Horizon.app/Contents/MacOS/horizon-launcher native-lock --update-lock .

# 2. Zip .hmod archive
mkdir -p target/horizon-mod
rm -f target/horizon-mod/souvenir.hmod
zip -rq target/horizon-mod/souvenir.hmod \
  horizon-mod.toml Cargo.toml Cargo.lock LICENSE README.md assets src -x "*.DS_Store"

# 3. Install into Horizon's native mods folder
cp target/horizon-mod/souvenir.hmod \
  "$HOME/Library/Application Support/horizon/horizon-native-mods/souvenir.hmod"

# 4. Build ALL enabled compatible mods together (DO NOT pass a single-mod path argument!)
/Applications/Horizon.app/Contents/MacOS/horizon-launcher native-build \
  --instance Horizon --trust-native-code
```

### 3.3 Post-Build Verification Checklist
1. Confirm `native-build` output shows **`Checking 3 mods`** (currently `appleskin_hzn`, `souvenir`, `voicechat` — note `eternity_world_map` and `minimap_worldmap_waypoints_reworked` are version-pinned to another Horizon build and skipped automatically).
2. Confirm `mod-souvenir` built cleanly with zero warnings/errors:
   ```bash
   grep -n -E "(mod-souvenir|souvenir|warning:|error(\[|:))" \
     "$HOME/Library/Application Support/horizon-launcher/native/build.log"
   ```
3. If `souvenir` is missing from `native-build`, check that `~/Library/Application Support/horizon/horizon-mods.txt` contains `mod.souvenir:true`!

---

## 4. Codebase Architecture (`souvenir/src/`)

The codebase strictly separates **pure-Rust testable logic** from **Horizon runtime glue (`lib.rs` + `src/mixins/`)**.

| File | Responsibility |
|---|---|
| `src/lib.rs` | Global `SharedState` mutex + lock-free atomics, Horizon `Hooks` impl, mixin entrypoints (`pub fn ...`), 3D/2D render passes, config & waypoint file I/O, `.wp` chat commands, hotkey handling, Auto Death detection. |
| `src/panel.rs` | Dark-glass in-game GUI (`Right Shift`), categorized **General / RENDER / MOVEMENT / INTERACTION** sidebar, scrollable content viewport, toggles, sliders, RGB color pickers, action buttons, interactive text input, live waypoint list, and `PanelCanvas` trait for headless unit testing. |
| `src/config.rs` | `SuiteConfig` TOML serializer/parser (`config/souvenir.toml`), strict clamping on non-finite / out-of-range values, tolerant of legacy/unknown keys. |
| `src/keybinds.rs` | All 16 keybind IDs/defaults, `SuiteKeybinds`, live formatting into compact sidebar badges (`RShift`, `C+X`) and full names (`Right Shift`). |
| `src/xray.rs` | X-Ray `Settings`, O(1) bitmask block classifier (`classify_block_bits`), category visibility filtering (valuable/common ores, spawners/vaults/sculk shriekers, containers, portals, fluids, redstone, structures). Independent of Gamma. |
| `src/render.rs` | `GammaSettings` & `GammaController`, `NoFogSettings`, `EspSettings` (glowing outlines + `show_self` + optional boxes/fills/tracers), 3D AABB geometry helpers (`box_edges`, `box_faces`, `tracer_origin`, `pack_argb`). |
| `src/block_esp.rs` | Configurable 3D Block ESP (`BlockEspSettings`, 6 categories: Spawners/Vaults, Chests/Storage, Portals, Sculk/Deep Dark, Rare/Special, Valuable Ores), chunk-stamp incremental tracker (`BlockEspTracker`), distance sorting. |
| `src/waypoints.rs` | `WaypointSettings`, `Waypoint`, `WaypointStore`, Nether/Overworld `x8` sync, world/dimension filtering, TOML persistence, rolling backup + restore merge, plain-text coordinate ledger (`coords-backup.txt`), UTC timestamp formatter, `.wp` chat command parser. |
| `src/elytra.rs` | Long-range (`128`–`5000` blk) End Ship / Elytra item frame / End City tracker, vanilla End City chunk placement seed predictor, `project_within_far` ray clamping, compass bearing/cardinal direction math. |
| `src/newchunks.rs` | Flowing-fluid (`water`/`lava` `level 1..=15`) classifier & tracker separating newly generated chunks (live server block updates) from previously visited chunks (pre-existing flowing fluid in loaded chunks). |
| `src/timer.rs` | Client tick speed multiplier (`0.10x`–`5.00x`, `2`–`100` TPS) feeding `Hooks::tick_target_millis`. |
| `src/scaffold.rs` | Block-under-feet placement planner, diagonal bridge connector, towering (`Space`), Safe Walk edge-sneak, Keep-Y height lock, safe/full block whitelist, `ServerboundSetCarriedItem` packet encoder. |
| `src/boatfly.rs` | 3D boat flight velocity/yaw controller, hover/glide modes, camera yaw lock, multiplayer anti-kick periodic downward nudge, fall-distance reset. |
| `src/freecam.rs` | Detached flying camera physics, mouse-look interception, noclip, interpolated camera pose, mouse-wheel speed scaling. |
| `src/autofish.rs` | Splash-sound + bobber-motion bite detector, auto-recast, configurable tick delays, low-durability rod protection, and zero-drift symmetric left/right Anti-AFK micro-strafe controller. |
| `src/bridging/` | Client-side reach-around edge block placement (`runtime.rs` geometry/raymarch + `support.rs` vanilla `use_item_on` / `swing` packet encoding for MP & SP fallback). |
| `assets/souvenir/lang/en_us.json` | Localized keybind category (`Souvenir`) and all 16 keybind labels. |

---

## 5. Native Bridges & Mixins (`horizon-mod.toml` + `src/mixins/`)

### Naming Rules
- Mod ID `souvenir` generates bridge accessor methods on `Game`: `game.__horizon_mixins_souvenir_<bridge_id>()`.
- Crate name `mod-souvenir` is imported in mixin helpers as `mod_souvenir::...`.
- Horizon keybind lookups in `fullbright.rs` use `mods.binding("souvenir", id, (default_key, 0))`.

### Declared Bridges (11)
All bridged on `horizon_client::game::Game`:
- `GET`: `settings`, `world`, `item_frames`, `pack`, `dim`, `level`, `remote`, `integrated`, `yaw`, `inventory`
- `GET_MUT`: `renderer`

### Declared Mixins (6)
| Mixin ID | Target | Kind | Purpose |
|---|---|---|---|
| `turn` | `Game::turn_player` | `HEAD` (cancellable) | Routes mouse look into Freecam when active. |
| `fullbright` | `Game::tick_frame_visuals` | `AFTER_CALL` (`self.hold_fullbright`) | Applies Gamma/fullbright, syncs camera far plane, syncs active dimension (zero-lock on unchanged), syncs live keybinds, probes singleplayer integrated server seed, caches Scaffold hotbar block slot, and drives incremental palette-accelerated chunk scans for Elytra Finder, NewChunks, and Block ESP. |
| `boatfly` | `Game::tick_boat` | `BEFORE_CALL` (`b.take_movement`) | Overrides controlled boat velocity, yaw, delta_rotation, and fall_distance before collision & MP sync. |
| `newchunks` | `Game::server_block` | `HEAD` | Intercepts live server block updates to detect flowing water/lava (`level 1..=15`) and promote chunks to **New**. |
| `xray_lod` | `Game::far_terrain_choice` | `HEAD` (cancellable) | Returns `(0, false)` while X-Ray is enabled to disable unfiltered Distant Terrain / LOD chunks and LOD worker lag. |
| `xray_visibility` | `Game::native_block_render_visibility` | `HEAD` | Lock-free `thread_local!` O(1) `BlockStateId -> u16` visibility lookup covering 100% of the block registry. |

---

## 6. Hard-Won Horizon API & Engine Gotchas

1. **`ConfigPath::owned_by` strict path ownership**:
   - `host.config_files()` ONLY permits paths owned by `mod_id` (`"souvenir"`):
     - `<mod_id>.<ext>` (e.g. `souvenir.toml`)
     - `<mod_id>-<rest>` (e.g. `souvenir-backup.toml`)
     - `<mod_id>/...` (anything inside `config/souvenir/`, auto-creating parent folders on `write`)
   - Paths with an underscore like `souvenir_waypoints.toml` are **rejected** with `ConfigFileError::NotOwned`! Always put auxiliary files under `souvenir/...`.
2. **Mod must be enabled in `horizon-mods.txt`**:
   - Simply dropping a new `.hmod` with a new `id` into `horizon-native-mods/` is NOT enough for `native-build` — `horizon-mods.txt` must list `mod.<id>:true`.
3. **Multiplayer & World Save Compatibility**:
   - Keep `side = "client"` in `horizon-mod.toml` so multiplayer servers do not reject connections.
   - Never add custom content blocks/items/biomes that alter world save registries. Only register the single `minecraft:stone` `BlockPart` sentinel so Horizon activates `BlockRenderVisibility`.
4. **X-Ray LOD & Registry Coverage**:
   - Without `xray_lod`, Horizon's Distant Terrain renders unfiltered far geometry while X-Ray is on and causes heavy lag.
   - Without `xray_visibility` (cached across the full registry), blocks without an explicit `BlockPart` registration aren't hidden. Both mixins together make X-Ray instant and lag-free.
5. **Far-Plane Projection for Distant Targets**:
   - Targets past GPU `depth_far` get clipped in both 3D rendering and `host.project()`.
   - Clamping distant world points along the exact camera ray to `safe_far = (camera_far * 0.78).clamp(96.0, 1600.0)` via `elytra::project_within_far` keeps beacons, boxes, and 2D screen-projected labels accurate even at 5,000+ blocks.
6. **Screen Projection (`host.project`)**:
   - `host.project([x, y, z])` returns `Option<[f32; 3]>` in NDC (`x, y` in `-1..1`, `None` when behind camera).
   - Convert to GUI `DrawContext` pixels of size `[w, h]`:
     - `sx = (ndc[0] + 1.0) * 0.5 * w`
     - `sy = (1.0 - ndc[1]) * 0.5 * h`
7. **Text Input on Custom `ModScreen`**:
   - Printable characters arrive in `Hooks::screen_char_typed_pre` (`event.c: char`).
   - Control keys (`key.keyboard.backspace`, `key.keyboard.enter`, `key.keyboard.escape`) arrive in `Hooks::screen_key_pressed_pre` (`event.key`).
   - Check `panel.is_text_focused()` BEFORE checking menu close hotkeys in `screen_key_pressed_pre` so typing never closes the panel.
8. **Client-Only Chat Commands (`Hooks::client_chat`)**:
   - Returning `Flow::Cancel` blocks the message from being sent to multiplayer servers while still allowing local chat output via `host.chat_line(Text::literal(...))`.
9. **Palette-Accelerated Incremental Chunk Scanning**:
   - Always cache `BlockStateId -> tag` in a `Mutex<Option<(usize, Vec<u8>)>>` keyed by `(registry_ptr, registry.len())`.
   - Skip unchanged chunks using `Arc::as_ptr(chunk) as usize` stamps.
   - Skip 16×16×16 chunk sections whose palette contains zero interesting states before iterating `0..4096`.
10. **Render Budgets & Clip Balance**:
    - Always check `event.draw.usage()` (`line_capacity - lines`, `quad_capacity - quads`) before pushing `WorldLine` / `WorldQuad` batches.
    - Keep `push_clip` / `pop_clip` strictly balanced in `panel.rs` (verified by unit tests).
11. **Player State Helpers**:
    - `host.client_session().client_server()` exposes `save_folder` (stable SP world key) and `address` (stable MP server key).
    - `host.living(player.entity())` exposes `alive(ro)` and `health(ro)` (used for Auto Death Waypoint) as well as `hand_item(ro, hand)` (used for AutoFish).
    - `player.selected_slot(ro)` reads the active hotbar index; `bridging::runtime::is_air(&block.name)` checks all air variants (`air`, `cave_air`, `void_air`).

---

## 7. Complete Keybind & Chat Command Reference

All 16 keybinds live under **Options → Controls → Souvenir** and live-sync into the GUI every 10 ticks:

| Mapping ID | Default Key | Action |
|---|---|---|
| `menu` | `Right Shift` | Open / close Souvenir config panel |
| `xray_toggle` | `X` | Toggle X-Ray |
| `gamma_toggle` | `G` | Toggle Gamma / Fullbright |
| `nofog_toggle` | `N` | Toggle NoFog |
| `esp_toggle` | `J` | Toggle Player ESP |
| `block_esp_toggle` | `R` | Toggle Block ESP |
| `waypoints_toggle` | `M` | Toggle Waypoints rendering |
| `waypoint_add` | `P` | Quick-add waypoint at current position |
| `elytra_toggle` | `Y` | Toggle Elytra Finder |
| `newchunks_toggle` | `H` | Toggle NewChunks |
| `timer_toggle` | `Z` | Toggle Timer |
| `scaffold_toggle` | `O` | Toggle Scaffold |
| `boatfly_toggle` | `V` | Toggle Boat Fly |
| `freecam_toggle` | `U` | Toggle Freecam |
| `autofish_toggle` | `K` | Toggle AutoFish |
| `bridging_toggle` | `B` | Toggle Bridging |

### Client-Side Waypoint Chat Commands (never sent to server)
- `.wp add [name] [x y z]` — add waypoint (defaults to auto-name and/or current position)
- `.wp del <name>` — delete waypoint (auto-refreshes `waypoints-backup.toml` first)
- `.wp toggle <name>` — show/hide waypoint
- `.wp list` — list saved waypoints, dimensions, coordinates, and distances
- `.wp backup` — write timestamped backup snapshots (`config/souvenir/backups/coords-*.txt` & `waypoints-*.toml`)
- `.wp restore` — restore any missing waypoints from `config/souvenir/waypoints-backup.toml`
- `.wp help` — display command usage in chat

---

## 8. Checklist for Adding a New Module

1. **Pure logic**: Create `souvenir/src/<feature>.rs` with `Settings` (+ `clamped()`), runtime controller/tracker, and unit tests.
2. **Keybind** (if toggleable): Add `KEY_*`, `DEFAULT_KEY_*`, update `ALL_DEFAULTS` & `SuiteKeybinds` in `src/keybinds.rs`, add localized label in `assets/souvenir/lang/en_us.json`, and register in `Hooks::register` in `src/lib.rs`.
3. **Config persistence**: Add field to `SuiteConfig`, TOML serialization, TOML parsing + clamping, and update round-trip tests in `src/config.rs`.
4. **Panel UI**: Add `Tab` variant (update `SIDEBAR_ITEMS`, `Tab::ALL`, `category`, `label`, `hotkey_badge`, `subtitle`, `enabled_indicator`), `ControlId` variants, `build_rows`, `toggle_control` / `apply_slider_at_x` / `set_color` / `apply_color_channel_at_x`, and update `General` hotkeys info row in `src/panel.rs`.
5. **Runtime integration**: Wire `mod <feature>;`, state fields, hotkey click handler, render/tick hooks, and `reset_world_state()` in `src/lib.rs` (plus `horizon-mod.toml` + `src/mixins/` only if engine-internal access is required).
6. **Docs & Version**: Bump version in `Cargo.toml`, `horizon-mod.toml`, `panel.rs::SUITE_VERSION`, and update both `souvenir/README.md` and root `README.md`.
7. **Verify**: Run `cargo test --lib` (0 warnings, all tests pass), `native-lock --update-lock .`, repack `souvenir.hmod`, copy to `horizon-native-mods/`, run `native-build --instance Horizon --trust-native-code`, and confirm 0 warnings in `build.log`.
