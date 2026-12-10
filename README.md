# Horizon Sandbox — Horizon Suite (`horizon_suite`)

A collection of client-side Rust native mods for **Horizon** (Minecraft `26.3`), centered on **Horizon Suite `v1.3.0`** — an all-in-one utility and render mod with an in-game tabbed configuration panel and persistent TOML settings.

> **Compatibility**: Built for **Horizon Nightly 2026-11-22** (`f1bb66f353cf67f2aa4665293fc75c8d91186fc7`, game `26.3`, mod API `0.2`). Marked `side = "client"` so it works in both **singleplayer** and **multiplayer** without requiring server-side installation.

---

## Repository Structure

```text
horizon-sandbox/
├── horizon-suite-f1bb66f/      # Active unified mod: Horizon Suite v1.3.0 (recommended)
│   ├── horizon-mod.toml        # Mod manifest, native bridges, and mixins
│   ├── Cargo.toml / Cargo.lock # Rust crate configuration
│   ├── assets/                 # Localization (en_us.json keybind names)
│   └── src/
│       ├── lib.rs              # Horizon Hooks registration & runtime integration
│       ├── panel.rs            # Right-Shift tabbed in-game config panel
│       ├── config.rs           # TOML persistence (<game_folder>/config/horizon_suite.toml)
│       ├── freecam.rs          # Freecam movement & camera engine
│       ├── autofish.rs         # AutoFish bite detection & rod safety controller
│       ├── xray.rs             # X-Ray block classification & visibility filters
│       ├── bridging/           # Reach-around edge block placement (SP & MP)
│       ├── render.rs           # Gamma (fullbright), NoFog, and 3D Player ESP logic
│       ├── elytra.rs           # End Ship / Elytra / End City scanner & seed predictor
│       ├── boatfly.rs          # 3D Boat Fly physics & multiplayer anti-kick controller
│       └── mixins/             # Native mixins (turn, fullbright/scanner, boatfly)
├── legacy/                     # Earlier standalone single-feature mods (archived)
│   ├── freecam-f1bb66f/
│   ├── autofish-f1bb66f/
│   ├── xray-f1bb66f/
│   └── bridgingmod-f1bb66f/
└── horizon-mod-template/       # Upstream Horizon native mod template (submodule)
```

---

## Included Modules & Keybinds

All keybinds are registered under **Options → Controls → Horizon Suite** and can be rebound freely.

| Module | Default Key | Summary |
|---|---|---|
| **Config Panel** | `Right Shift` | Opens the dark-glass tabbed configuration UI with toggles, sliders, color presets, and `Save` / `Reload` / `Reset` controls. |
| **Freecam** | `U` | Detached flying camera (`WASD`, `Space` up, `Left Shift` down, `Left Ctrl` sprint boost, mouse wheel speed adjustment) with toggleable noclip. |
| **AutoFish** | `K` | Automatic bite detection (splash sound + bobber motion), configurable reel/recast delays, auto-recast, and rod durability protection. |
| **X-Ray** | `X` | Chunk-mesher block hiding with live per-category filters (valuable ores, common ores, spawners, containers, portals, fluids, redstone, structures). Completely independent of Gamma. |
| **Bridging** | `B` | Client-side reach-around block placement over block edges in both multiplayer (vanilla `use_item_on` + `swing` packets) and singleplayer. |
| **Gamma** | `G` | Fullbright lightmap override and configurable brightness multiplier (`1.0x`–`15.0x`) that works in singleplayer and multiplayer without modifying `options.txt`. |
| **NoFog** | `N` | Independent fog removal toggles for atmospheric/distance, underwater, lava, and powder snow fog. |
| **Player ESP** | `J` | 3D wireframe bounding boxes, translucent fills, crosshair tracers, see-through-walls toggle, forced name tags, sneaking highlight color, customizable RGB colors, range, line width, fill opacity, and `Show Self`. |
| **Elytra Finder** | `Y` | Live End Ship / Elytra item frame / End City scanner across loaded chunks (no seed required) plus optional vanilla seed-based End City grid prediction beyond render distance, 3D boxes, sky beacons, tracers, top-left HUD compass radar, and chat discovery alerts. |
| **Boat Fly** | `V` | Smooth 3D flight while riding boats (`WASD` move, `Space` ascend, `Left Ctrl` descend, `Left Shift` dismount) with configurable speeds, hover/glide modes, camera yaw lock, multiplayer anti-kick, and zero fall damage. |

---

## Feature Details

### Config Panel & File Persistence
- Press **`Right Shift`** in-game to open the **Horizon Suite Panel** (10 tabs: *General*, *Freecam*, *AutoFish*, *X-Ray*, *Bridging*, *Gamma*, *NoFog*, *Player ESP*, *Elytra*, *Boat Fly*).
- Changes apply live and save automatically to:
  ```text
  <game_folder>/config/horizon_suite.toml
  ```
  On macOS with the default Horizon instance: `~/Library/Application Support/horizon/config/horizon_suite.toml`.
- Includes **`Save`**, **`Reload`** (re-reads edits made externally to `horizon_suite.toml`), and **`Reset`** (restores defaults) buttons.

### Freecam (`U`)
- Detaches the camera from the player body while suppressing player movement and turning.
- **Controls**: `W/A/S/D` move, `Space` up, `Left Shift` down, `Left Ctrl` `2x` speed boost, mouse wheel scales speed smoothly.
- **Settings**: `noclip` (default `true`), `speed` (`0.05`–`8.00`, default `1.00`).

### AutoFish (`K`)
- Combines bobber splash sound cues and downward bobber velocity/displacement motion detection (`detect_motion`, default `true`).
- Automatically reels in on bite and recasts after configurable tick delays.
- **Rod protection** (`protect_rod`, default `true`) stops fishing once remaining rod durability drops to or below `min_durability` (`1`–`20`, default `5`).

### X-Ray (`X`)
- Hooks chunk meshing via `BlockRenderVisibilityEvent` so hidden blocks never emit faces and automatically refreshes loaded chunks when toggled or when filters change.
- **Categories**: `valuable_ores`, `common_ores`, `spawners`, `containers`, `portals` (on by default), plus `fluids`, `redstone`, `structures` (off by default).
- Independent of Gamma — toggling X-Ray never alters your Gamma or fullbright state.

### Bridging (`B`)
- Enables reach-around block placement beneath or ahead of the block you are standing on without sneaking over the edge.
- Works on multiplayer servers (sending standard vanilla placement and hand-swing packets) and in singleplayer, with accurate unit-cell entity obstruction checks.

### Gamma (`G`)
- Injects right after `Game::hold_fullbright` to apply true lightmap fullbright (`fullbright = true`) or a custom brightness multiplier (`1.0x`–`15.0x`, default `15.0x`) without ever mutating `options.txt`.
- Restores your original brightness cleanly whenever disabled or leaving a world.

### NoFog (`N`)
- Uses `Hooks::render_fog` to push fog planes out (`1_000_000`–`2_000_000`) independently for `atmospheric`, `water`, `lava`, and `powder_snow` fog.

### Player ESP (`J`)
- Renders 3D wireframe bounding boxes, translucent box fills, and crosshair tracers for nearby players, with optional forced name tags and `WorldDepth::ThroughWalls` vs depth-tested rendering.
- Configurable `range` (`16`–`256` blocks, default `128`), `line_width` (`1.0`–`6.0`, default `2.0`), `fill_alpha` (`0.00`–`1.00`, default `0.20`), `color` (`#FF5555`), `sneak_color` (`#FFAA00`), and `show_self`.

### Elytra Dungeon Finder (`Y`)
- **Live chunk & entity scanner** (works in singleplayer and multiplayer with no seed): detects confirmed **Elytra item frames**, **End Ships** (Dragon Heads / Brewing Stands), and **End Cities** (Purpur clusters) using an L1-cache-friendly block state tag table.
- **Optional seed prediction**: auto-reads singleplayer `level.seed` (or uses an optional manual `seed` in `[elytra_finder]` for multiplayer) to project vanilla `minecraft:end_cities` candidate locations beyond render distance.
- **Visuals & alerts**: 3D boxes, tall sky beacons, crosshair tracers, top-left HUD compass radar showing nearest targets with bearing arrows and distances, and chat discovery alerts.

### Boat Fly (`V`)
- Hooks `Game::tick_boat` right before `b.take_movement` / `entities_resolve`, keeping real block/world-border collisions, smooth seat interpolation, and automatic multiplayer `MoveVehicleRequest` packets intact.
- **Controls**: `WASD` fly, `Space` ascend, `Left Ctrl` descend, `Left Shift` dismount safely.
- **Settings**: `horizontal_speed` (`0.10`–`4.00 b/t`, default `0.90`), `vertical_speed` (`0.05`–`2.00 b/t`, default `0.45`), `hover` (zero gravity, default `true`), `glide_speed` (`0.00`–`0.25 b/t`, default `0.02`), `lock_yaw` (360° camera-aligned WASD flight, default `true`), `anti_kick` (periodic `-0.04 b/t` nudge every 25 airborne ticks, default `true`), and `cancel_fall` (zeros `fall_distance`, default `true`).

---

## Configuration File (`config/horizon_suite.toml`)

```toml
[general]
chat_feedback = true

[freecam]
noclip = true
speed = 1.00

[autofish]
enabled = true
recast = true
reel_delay = 2
recast_delay = 15
protect_rod = true
min_durability = 5
detect_motion = true

[xray]
enabled = false
valuable_ores = true
common_ores = true
spawners = true
containers = true
portals = true
fluids = false
redstone = false
structures = false

[bridging]
enabled = true

[gamma]
enabled = false
fullbright = true
level = 15.00

[nofog]
enabled = false
atmospheric = true
water = true
lava = true
powder_snow = true

[esp]
enabled = false
box = true
fill = true
tracers = false
through_walls = true
nametags = true
show_self = false
range = 128.0
line_width = 2.00
fill_alpha = 0.20
color = "#FF5555"
sneak_color = "#FFAA00"

[elytra_finder]
enabled = false
end_only = true
show_elytra = true
show_ships = true
show_cities = true
show_predicted = true
box = true
beacon = true
tracers = true
hud = true
chat_alerts = true
through_walls = true
range = 512.0
line_width = 2.50
elytra_color = "#00F5FF"
ship_color = "#FFAA00"
city_color = "#D946EF"
seed = ""

[boat_fly]
enabled = false
horizontal_speed = 0.90
vertical_speed = 0.45
hover = true
glide_speed = 0.02
lock_yaw = true
anti_kick = true
cancel_fall = true
```

---

## Building, Testing & Installing (macOS)

### Prerequisites
- **Horizon Launcher** (`/Applications/Horizon.app/Contents/MacOS/horizon-launcher`) with a Horizon `f1bb66f` (`26.3`) instance configured.
- Rust toolchain (only needed if running standalone unit tests with `cargo test`).

### 1. Package & Install `horizon_suite.hmod`

From `horizon-suite-f1bb66f/`:

```bash
# Refresh the clean registry-only Cargo.lock for Horizon's native mod builder
/Applications/Horizon.app/Contents/MacOS/horizon-launcher native-lock --update-lock .

# Package the .hmod archive
mkdir -p target/horizon-mod
rm -f target/horizon-mod/horizon_suite.hmod
zip -rq target/horizon-mod/horizon_suite.hmod \
  horizon-mod.toml Cargo.toml Cargo.lock LICENSE README.md assets src \
  -x "*.DS_Store"

# Copy into Horizon's native mods folder
cp target/horizon-mod/horizon_suite.hmod \
  "$HOME/Library/Application Support/horizon/horizon-native-mods/horizon_suite.hmod"
```

### 2. Build Native Mods for Your Horizon Instance

```bash
/Applications/Horizon.app/Contents/MacOS/horizon-launcher native-build \
  --instance Horizon --trust-native-code
```

> Do not pass a single-mod path argument if you want Horizon to keep all other installed native mods compiled alongside `horizon_suite`.

### 3. Running Unit Tests

The pure-Rust modules (`freecam`, `autofish`, `xray`, `bridging`, `render`, `elytra`, `boatfly`, `config`, `panel`) include **48 unit tests**. Because `Cargo.toml` references Horizon's SDK path `.horizon/sdk/api`, symlink it temporarily when running `cargo test --lib` (and re-run `horizon-launcher native-lock --update-lock .` before repacking):

```bash
mkdir -p .horizon/sdk
ln -s "$HOME/Library/Application Support/horizon-launcher/native/source/f1bb66f353cf67f2aa4665293fc75c8d91186fc7/crates/mod-api" .horizon/sdk/api
cargo test --lib
rm -rf .horizon
/Applications/Horizon.app/Contents/MacOS/horizon-launcher native-lock --update-lock .
```

---

## Native Mixins & Bridges

`horizon_suite` uses three targeted client-side mixins declared in [`horizon-suite-f1bb66f/horizon-mod.toml`](horizon-suite-f1bb66f/horizon-mod.toml):

| Mixin ID | Target | Kind | Purpose |
|---|---|---|---|
| `turn` | `horizon_client::game::perspective::Game<'_>::turn_player` | `HEAD` (cancellable) | Routes mouse look into Freecam when active. |
| `fullbright` | `horizon_client::game::render_tick::Game::tick_frame_visuals` | `AFTER_CALL` (`self.hold_fullbright`) | Applies standalone Gamma/fullbright override and drives Elytra Finder chunk & entity scanning. |
| `boatfly` | `horizon_client::game::boats::Game::tick_boat` | `BEFORE_CALL` (`b.take_movement`) | Overrides controlled boat velocity/yaw/fall distance before collision resolution and multiplayer packet sync. |

---

## License

Licensed under the **MIT License** — see [`horizon-suite-f1bb66f/LICENSE`](horizon-suite-f1bb66f/LICENSE).
