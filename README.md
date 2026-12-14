# Souvenir (`souvenir`)

A client-side Rust native utility and render client for **Horizon** (Minecraft `26.3`), currently **Souvenir `v1.7.0`** — featuring a categorized (**Render** / **Movement** / **Interaction**) in-game configuration panel, live keybind sync, persistent TOML settings, and waypoint coordinate backups.

> **Compatibility**: Built for **Horizon Nightly 2026-11-22** (`f1bb66f353cf67f2aa4665293fc75c8d91186fc7`, game `26.3`, mod API `0.2`). Marked `side = "client"` so it works in both **singleplayer** and **multiplayer** without requiring server-side installation.

---

## Repository Structure

```text
horizon-sandbox/
├── souvenir/                   # Active unified client: Souvenir v1.7.0
│   ├── horizon-mod.toml        # Mod manifest, native bridges, and mixins
│   ├── Cargo.toml / Cargo.lock # Rust crate configuration
│   ├── assets/                 # Localization (en_us.json keybind names)
│   └── src/
│       ├── lib.rs              # Horizon Hooks registration & runtime integration
│       ├── panel.rs            # Categorized Render / Movement / Interaction config panel
│       ├── keybinds.rs         # Live keybind sync & key formatting from Horizon settings
│       ├── config.rs           # TOML persistence (<game_folder>/config/souvenir.toml)
│       ├── xray.rs             # Lock-free X-Ray block classification & visibility filters
│       ├── render.rs           # Gamma (fullbright), NoFog, and Outline Player ESP logic
│       ├── block_esp.rs        # Configurable 3D Block ESP (spawners, chests, portals, sculk, rare)
│       ├── waypoints.rs        # 3D/2D Waypoints, Nether/Overworld sync & coordinate file backups
│       ├── elytra.rs           # Long-range End Ship / Elytra / End City scanner & seed predictor
│       ├── newchunks.rs        # NewChunks flowing-fluid tracker & chunk highlight engine
│       ├── timer.rs            # Client game tick speed multiplier
│       ├── scaffold.rs         # Automatic block-under-feet placement, safe-walk & tower engine
│       ├── boatfly.rs          # 3D Boat Fly physics & multiplayer anti-kick controller
│       ├── freecam.rs          # Freecam movement & camera engine
│       ├── autofish.rs         # AutoFish bite detection, rod safety & Anti-AFK controller
│       ├── bridging/           # Reach-around edge block placement (SP & MP)
│       └── mixins/             # Native mixins (turn, fullbright, boatfly, newchunks, xray_lod, xray_visibility)
├── legacy/                     # Earlier standalone single-feature mods (archived)
│   ├── freecam-f1bb66f/
│   ├── autofish-f1bb66f/
│   ├── xray-f1bb66f/
│   └── bridgingmod-f1bb66f/
└── horizon-mod-template/       # Upstream Horizon native mod template (submodule)
```

---

## Included Modules & Default Keybinds

All keybinds are registered under **Options → Controls → Souvenir** and can be rebound freely. The in-game panel automatically syncs and displays your **live** bound keys across the sidebar, toggles, General summary, and footer close hint.

| Category | Module | Default Key | Summary |
|---|---|---|---|
| **General** | **Config Panel** | `Right Shift` | Opens the categorized dark-glass configuration UI with toggles, sliders, color presets, and `Save` / `Reload` / `Reset` controls. |
| **Render** | **X-Ray** | `X` | Lock-free O(1) full-registry chunk-mesher block hiding with automatic LOD suppression (no unfiltered far blocks or LOD lag), live category filters, and Sculk Shrieker detection. Independent of Gamma. |
| **Render** | **Gamma** | `G` | Fullbright lightmap override and configurable brightness multiplier (`1.0x`–`15.0x`) that works in singleplayer and multiplayer without modifying `options.txt`. |
| **Render** | **NoFog** | `N` | Independent fog removal toggles for atmospheric/distance, underwater, lava, and powder snow fog. |
| **Render** | **Player ESP** | `J` | Native glowing player silhouette outlines (`entity_outline`) with self-view enabled by default (`Show Self` in F5 / Freecam), forced name tags, sneaking color, and optional boxes/fills/tracers. |
| **Render** | **Block ESP** | `R` | Configurable 3D highlights (boxes, fills, optional tracers, per-category RGB colors) for **Spawners/Vaults**, **Chests/Storage**, **End & Nether Portals**, **Sculk/Ancient City**, **Rare/Special**, and optional **Valuable Ores**. |
| **Render** | **Waypoints** | `M` / `P` | 3D beacons, floating projected labels, Nether/Overworld `x8` sync, Auto Death Waypoint, `.wp` client chat commands, and automatic + on-demand coordinate file backups (`config/souvenir/waypoints.toml`, `coords-backup.txt`, `backups/`). |
| **Render** | **Elytra Finder** | `Y` | Long-range (`128`–`5000` blk, default `2048`) End Ship / Elytra / End City scanner with automatic singleplayer integrated-server seed prediction, far-clip projected 3D beacons/boxes/tracers, HUD compass radar, and chat discovery alerts. |
| **Render** | **NewChunks** | `H` | Highlights newly generated chunks (live flowing water/lava block updates) vs previously visited chunks (pre-existing flowing fluids in chunk sections) with configurable Y level, range, opacity, outline, and colors. |
| **Movement** | **Timer** | `Z` | Adjusts client tick speed (`0.10x`–`5.00x`, `2.0`–`100.0` TPS) via Horizon's `tick_target_millis` hook. |
| **Movement** | **Scaffold** | `O` | Automatically places solid building blocks beneath your feet while moving, bridging diagonally, or towering (`Space`), with hotbar auto-switch, Safe Walk edge-sneak, Keep-Y height lock, and place delay. |
| **Movement** | **Boat Fly** | `V` | Smooth 3D flight while riding boats (`WASD` move, `Space` ascend, `Left Ctrl` descend, `Left Shift` dismount) with configurable speeds, hover/glide modes, camera yaw lock, multiplayer anti-kick, and zero fall damage. |
| **Movement** | **Freecam** | `U` | Detached flying camera (`WASD`, `Space` up, `Left Shift` down, `Left Ctrl` sprint boost, mouse wheel speed adjustment) with toggleable noclip. |
| **Interaction** | **AutoFish** | `K` | Automatic bite detection (splash sound + bobber motion), configurable reel/recast delays, auto-recast, rod durability protection, and **Anti-AFK** subtle symmetric left/right micro-strafing. |
| **Interaction** | **Bridging** | `B` | Client-side reach-around block placement over block edges in both multiplayer (vanilla `use_item_on` + `swing` packets) and singleplayer. |

---

## Building, Testing & Installing (macOS)

### 1. Package & Install `souvenir.hmod`

From `souvenir/`:

```bash
# Refresh the clean registry-only Cargo.lock for Horizon's native mod builder
/Applications/Horizon.app/Contents/MacOS/horizon-launcher native-lock --update-lock .

# Package the .hmod archive
mkdir -p target/horizon-mod
rm -f target/horizon-mod/souvenir.hmod
zip -rq target/horizon-mod/souvenir.hmod \
  horizon-mod.toml Cargo.toml Cargo.lock LICENSE README.md assets src \
  -x "*.DS_Store"

# Copy into Horizon's native mods folder
cp target/horizon-mod/souvenir.hmod \
  "$HOME/Library/Application Support/horizon/horizon-native-mods/souvenir.hmod"
```

### 2. Build Native Mods for Your Horizon Instance

```bash
/Applications/Horizon.app/Contents/MacOS/horizon-launcher native-build \
  --instance Horizon --trust-native-code
```

> Do not pass a single-mod path argument if you want Horizon to keep all other installed native mods compiled alongside `souvenir`.

### 3. Running Unit Tests

The pure-Rust modules include **74 unit tests** covering `freecam`, `autofish`, `xray`, `bridging`, `render`, `block_esp`, `waypoints`, `elytra`, `newchunks`, `boatfly`, `timer`, `scaffold`, `keybinds`, `config`, and `panel`:

```bash
mkdir -p .horizon/sdk
ln -s "$HOME/Library/Application Support/horizon-launcher/native/source/f1bb66f353cf67f2aa4665293fc75c8d91186fc7" .horizon/sdk/api
cargo test --lib
rm -rf .horizon
/Applications/Horizon.app/Contents/MacOS/horizon-launcher native-lock --update-lock .
```

---

## Native Mixins & Bridges

`souvenir` uses six targeted client-side mixins declared in [`souvenir/horizon-mod.toml`](souvenir/horizon-mod.toml):

| Mixin ID | Target | Kind | Purpose |
|---|---|---|---|
| `turn` | `horizon_client::game::perspective::Game<'_>::turn_player` | `HEAD` (cancellable) | Routes mouse look into Freecam when active. |
| `fullbright` | `horizon_client::game::render_tick::Game::tick_frame_visuals` | `AFTER_CALL` (`self.hold_fullbright`) | Applies standalone Gamma/fullbright, syncs live keybinds & camera far plane, probes integrated server seed, and drives Elytra & NewChunks scans. |
| `boatfly` | `horizon_client::game::boats::Game::tick_boat` | `BEFORE_CALL` (`b.take_movement`) | Overrides controlled boat velocity/yaw/fall distance before collision resolution and multiplayer packet sync. |
| `newchunks` | `horizon_client::game::remote::Game::server_block` | `HEAD` | Detects live server flowing-fluid (`water`/`lava` `level 1..=15`) block updates to mark newly generated chunks. |
| `xray_lod` | `horizon_client::game::render_settings::Game::far_terrain_choice` | `HEAD` (cancellable) | Suppresses unfiltered Horizon Distant Terrain / LOD rendering and LOD background workers while X-Ray is enabled. |
| `xray_visibility` | `horizon_client::game::native_hooks::block_render_visibility::Game::native_block_render_visibility` | `HEAD` | Lock-free O(1) cached full-registry block state visibility filter (hides all non-whitelisted blocks, eliminates stray geometry lag). |

---

## License

Licensed under the **MIT License** — see [`souvenir/LICENSE`](souvenir/LICENSE).
