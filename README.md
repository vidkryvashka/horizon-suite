# Souvenir (`souvenir`) — v1.9.0

All-in-one client-side Rust native utility and render client for **Horizon** (Minecraft `26.3`), featuring a **SalHack / Meteor-style draggable ClickGUI** with a **smooth monospace TTF font** (`Source Code Pro`), **Safe Mode ON by default** (render-tweaks-only killswitch), live keybind sync, persistent TOML settings, and waypoint coordinate backups.

> **Compatibility**: Built for **Horizon Nightly 2026-12-13** (`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`, game `26.3`, mod API `0.2`). Marked `side = "client"` — works in both **singleplayer** and **multiplayer** without requiring server-side installation.
>
> **Updating to future Horizon releases**: See [UPDATING.md](UPDATING.md).

---

## ClickGUI & Safe Mode

- Press your configured menu key (default **`Right Shift`**, rebindable under **Options → Controls → Souvenir → Open Config Panel**) to open the **Souvenir ClickGUI**.
- **SalHack / Meteor-style category plates**: four floating, draggable, collapsible category plates — **RENDER**, **MOVEMENT**, **INTERACTION**, and **CLIENT**:
  - **Left-click a module** to toggle it ON/OFF immediately.
  - **Right-click a module** (or click the **`>`** button on its right edge) to open its scrollable **Module Settings Window** (toggles, sliders, RGB color pickers, and waypoint editor). Press **`ESC`** or **`< Back`** to return to the plates.
  - **Drag a plate header** to move plates freely; **right-click a header** (or click `v`/`>`) to collapse/expand it; click **`Layout`** in the top bar to reset positions.
  - Live rebound keybind badges update automatically whenever you rebind keys in Minecraft's Controls menu.
- **Safe Mode trigger (default `ON`)**:
  - Enabled by default (`safe_mode = true`) so non-render gameplay modules start safely disabled and locked.
  - Toggle via the **`SAFE MODE`** pill in the ClickGUI top bar, the **`Safe Mode`** row in the **CLIENT** plate, or its rebindable hotkey (**Options → Controls → Souvenir → Toggle Safe Mode**).
  - When **Safe Mode** is ON, all non-render features (**Movement**: Timer, Scaffold, Boat Fly; **Interaction**: AutoClicker, AutoFish, Bridging) are immediately disabled, reset, and locked against enabling, while all **Render** tweaks (including **Freecam**, **Zoom**, **Mob ESP**, **Chunk Borders**, **Shulker View**, and **Better Tooltips**) remain fully usable.

---

## Where Config & Waypoint Coordinates Are Stored

All files are stored inside your Horizon instance's `config/` directory (`<game_folder>/config/`). On macOS, the default Horizon instance folder is **`~/Library/Application Support/horizon/`**:

| Data | Relative Path (`<game_folder>/...`) | Default macOS Path |
|---|---|---|
| **Client Config** | `config/souvenir.toml` | `~/Library/Application Support/horizon/config/souvenir.toml` |
| **Waypoints Database (TOML)** | `config/souvenir/waypoints.toml` | `~/Library/Application Support/horizon/config/souvenir/waypoints.toml` |
| **Rolling Waypoints Backup** | `config/souvenir/waypoints-backup.toml` | `~/Library/Application Support/horizon/config/souvenir/waypoints-backup.toml` |
| **Human-Readable Coords Ledger** | `config/souvenir/coords-backup.txt` | `~/Library/Application Support/horizon/config/souvenir/coords-backup.txt` |
| **Timestamped Snapshots** | `config/souvenir/backups/waypoints-<ts>.toml` & `coords-<ts>.txt` | `~/Library/Application Support/horizon/config/souvenir/backups/` |

> Legacy `config/horizon_suite.toml` is automatically migrated on first load if `config/souvenir.toml` does not exist yet.

---

## Modules & Default Keybinds

All keybinds are registered under **Options → Controls → Souvenir** and can be rebound freely.

### Client (General)
| Module / Action | Default Key | Highlights |
|---|---|---|
| **ClickGUI** | `Right Shift` | Draggable, collapsible category plates (**RENDER** / **MOVEMENT** / **INTERACTION** / **CLIENT**) rendered with a smooth anti-aliased monospace TrueType font (`souvenir:mono`), Module Settings windows, live keybind sync, and `Layout` / `Save` / `Reload` / `Reset` controls. |
| **Safe Mode** | `Unbound` *(default ON, GUI top bar)* | Enabled by default; disables and locks all non-render modules (Movement & Interaction), leaving only pure Render tweaks active. |

### Render *(Allowed in Safe Mode)*
| Module | Default Key | Highlights |
|---|---|---|
| **X-Ray** | `X` | Lock-free O(1) full-registry chunk-mesher filter with automatic Distant Terrain / LOD suppression (no unfiltered far blocks or LOD lag), live category toggles, and Sculk Shrieker detection — independent of Gamma. |
| **Gamma** | `Unbound` | Fullbright lightmap override and configurable brightness multiplier (`1.0x`–`15.0x`) for singleplayer and multiplayer without touching `options.txt`. |
| **NoFog** | `Unbound` | Independent fog removal toggles for atmospheric/distance, underwater, lava, and powder snow fog. |
| **Player ESP** | `Unbound` | Native glowing player silhouette outlines (`entity_outline`), automatic nickname / team color inheritance (`Inherit Nickname / Team Color` with named, `#RRGGBB`, gradient, and legacy `§` color support + configurable fallback colors), self-view (`Show Self` in F5 / Freecam), forced name tags, optional boxes/fills/tracers, and range (`16`–`256`). |
| **Mob ESP** | `Unbound` | Glowing entity outlines, 3D boxes, translucent fills, and crosshair tracers with independent toggles & RGB colors for **Hostile Mobs**, **Bosses** (Warden, Wither, Ender Dragon, Elder Guardian), **Passive Mobs**, and **Dropped Items**. |
| **Block ESP** | `Unbound` | Configurable 3D highlights (wireframe boxes, translucent fills, optional tracers, see-through-walls, range `16`–`256`) with per-category toggles & RGB colors for **Spawners/Vaults**, **Chests/Storage** (chests, ender chests, barrels, shulkers, pots), **End & Nether Portals**, **Sculk/Ancient City** (shriekers, catalysts, reinforced deepslate), **Rare/Special** (beacons, amethyst, suspicious sand/gravel, creaking hearts), and optional **Valuable Ores**. |
| **Chunk Borders** | `Unbound` | F3+G style 3D chunk boundary pillars, configurable neighbor chunk radius (`0`–`3`), 16-block vertical section rings, 4-block sub-grid, line width, through-walls toggle, and custom RGB colors. |
| **Waypoints** | `Unbound` / `P` *(Quick Add)* | 3D horizon-clamped beacons, marker boxes, screen-projected floating name/distance/coord labels, Nether/Overworld `x8` sync, Auto Death Waypoint, in-panel name input & waypoint manager, `.wp` client chat commands (`.wp add|del|toggle|list|backup|restore`), and multi-tier coordinate backups under `config/souvenir/`. |
| **Elytra Finder** | `Y` | Long-range (`128`–`5000` blk, default `2048`) End Ship / Elytra item frame / End City scanner, automatic singleplayer integrated-server seed prediction (+ optional manual MP `seed`), far-clip projected 3D beacons/boxes/tracers, top-left HUD compass radar, and chat discovery alerts. |
| **NewChunks** | `Unbound` | Highlights newly generated chunks (live flowing water/lava `BlockUpdate` / `SectionBlocksUpdate`) vs previously visited chunks (pre-existing flowing fluids in loaded chunks) with configurable Y plane, range (`64`–`1024`), fill opacity, outline width, and RGB colors. |
| **Freecam** | `Left Super` | Detached client-side flying camera (`WASD`, `Space` up, `Left Shift` down, `Left Ctrl` `2x` boost, mouse-wheel speed scaling) with toggleable noclip. Lives on the **RENDER** plate and remains available in Safe Mode. |
| **Zoom** | `C` | Smooth FOV magnification (`1.5x`–`15.0x`, default `4.0x`), mouse-wheel zoom scaling while zoomed, hold or toggle mode, and automatic mouse sensitivity damping. |
| **Shulker View** | *Always active (toggleable)* | Displays a sleek dark-glass **9x3 Shulker Box inventory preview** with item icons, stack counts, durability bars, and shulker dye accent tint when hovering any Shulker Box in inventories. |
| **Better Tooltips** | *Always active (toggleable)* | Enhances item tooltips with color-coded exact durability (`remaining / max (%)`), food hunger & saturation values, furnace fuel burn duration & smeltable item count, composter chance %, anvil repair cost, and max stack / item ID / container occupancy summary. |

### Movement *(Disabled in Safe Mode)*
| Module | Default Key | Highlights |
|---|---|---|
| **Timer** | `Z` | Client-side game tick speed multiplier (`0.10x`–`5.00x`, `2.0`–`100.0` TPS) via `Hooks::tick_target_millis`. |
| **Scaffold** | `Unbound` | Automatic block placement beneath your feet while moving, diagonal bridging, or towering (`Space`), with hotbar auto-switch, Safe Walk edge-sneak, Keep-Y height lock, hand swing, and placement cooldown. |
| **Boat Fly** | `V` | Smooth 3D flight while riding boats (`WASD` move, `Space` ascend, `Left Ctrl` descend, `Left Shift` dismount), configurable horizontal (`0.10`–`4.00 b/t`) and vertical (`0.05`–`2.00 b/t`) speeds, hover/glide modes, camera yaw lock, multiplayer anti-kick, and zero fall damage. |

### Interaction *(Disabled in Safe Mode)*
| Module | Default Key | Highlights |
|---|---|---|
| **AutoClicker** | `Unbound` | Configurable left-click (Attack) and right-click (Use) auto-clicker with randomized Min/Max CPS (`1.0`–`20.0`), hold-only or continuous mode, and 1.9+ weapon attack cooldown sync. |
| **AutoFish** | `K` | Splash-sound + bobber-motion bite detection, auto-recast, configurable reel/recast tick delays, rod durability protection, and **Anti-AFK** (subtle, zero-drift symmetric left/right micro-strafes on a configurable `10`–`120s` interval). |
| **Bridging** | `B` | Client-side reach-around block placement over edges (vanilla `use_item_on` + `swing` packets for multiplayer servers, plus singleplayer fallback and unit-cell obstruction checks). |

---

## Repository Structure

```text
souvenir-clinet/
├── horizon-mod.toml            # Mod manifest, native bridges, and mixins
├── Cargo.toml / Cargo.lock     # Rust crate configuration & registry-only lockfile
├── UPDATING.md                 # Step-by-step guide for updating to new Horizon releases
├── README.md                   # Documentation, modules, schema & build instructions
├── LICENSE                     # MIT License
├── assets/
│   └── souvenir/
│       ├── font/               # Smooth monospace TrueType font (mono.json + mono.ttf)
│       └── lang/en_us.json     # Keybind localization strings
└── src/
    ├── lib.rs                  # Horizon Hooks registration, Safe Mode enforcement & runtime
    ├── panel.rs                # SalHack / Meteor-style ClickGUI plates & settings modal
    ├── keybinds.rs             # Live keybind sync & key formatting from Horizon settings
    ├── config.rs               # TOML persistence (<game_folder>/config/souvenir.toml)
    ├── xray.rs                 # Lock-free X-Ray block classification & visibility filters
    ├── render.rs               # Gamma (fullbright), NoFog, and Outline Player ESP logic
    ├── mob_esp.rs              # Mob & Entity ESP (hostile, boss, passive, dropped items)
    ├── block_esp.rs            # Configurable 3D Block ESP (spawners, chests, portals, sculk, rare)
    ├── chunk_borders.rs        # F3+G style 3D chunk boundary & section grid renderer
    ├── waypoints.rs            # 3D/2D Waypoints, Nether/Overworld sync & coordinate file backups
    ├── elytra.rs               # Long-range End Ship / Elytra / End City scanner & seed predictor
    ├── newchunks.rs            # NewChunks flowing-fluid tracker & chunk highlight engine
    ├── freecam.rs              # Freecam movement & camera engine
    ├── zoom.rs                 # Smooth FOV Zoom (default C), scroll zoom & sensitivity scaling
    ├── tooltips.rs             # Shulker View (9x3 preview) & Better Item Tooltips
    ├── timer.rs                # Client game tick speed multiplier
    ├── scaffold.rs             # Automatic block-under-feet placement, safe-walk & tower engine
    ├── boatfly.rs              # 3D Boat Fly physics & multiplayer anti-kick controller
    ├── autoclicker.rs          # Configurable CPS AutoClicker with 1.9+ weapon cooldown sync
    ├── autofish.rs             # AutoFish bite detection, rod safety & Anti-AFK controller
    ├── bridging/               # Reach-around edge block placement (SP & MP)
    └── mixins/                 # Native mixins (turn, fullbright, boatfly, newchunks, xray_lod, xray_visibility)
```

---

## Native Mixins & Bridges

`souvenir` uses six targeted client-side mixins declared in [horizon-mod.toml](horizon-mod.toml):

| Mixin ID | Target | Kind | Purpose |
|---|---|---|---|
| `turn` | `horizon_client::game::perspective::Game<'_>::turn_player` | `HEAD` (cancellable) | Routes mouse look into Freecam when active. |
| `fullbright` | `horizon_client::game::render_tick::Game::tick_frame_visuals` | `AFTER_CALL` (`self.hold_fullbright`) | Applies standalone Gamma/fullbright, syncs live keybinds & camera far plane, probes integrated server seed, and drives Elytra, Block ESP & NewChunks scans. |
| `boatfly` | `horizon_client::game::boats::Game::tick_boat` | `BEFORE_CALL` (`b.take_movement`) | Overrides controlled boat velocity/yaw/fall distance before collision resolution and multiplayer packet sync. |
| `newchunks` | `horizon_client::game::remote::Game::server_block` | `HEAD` | Detects live server flowing-fluid (`water`/`lava` `level 1..=15`) block updates to mark newly generated chunks. |
| `xray_lod` | `horizon_client::game::render_settings::Game::far_terrain_choice` | `HEAD` (cancellable) | Suppresses unfiltered Horizon Distant Terrain / LOD rendering and LOD background workers while X-Ray is enabled. |
| `xray_visibility` | `horizon_client::game::native_hooks::block_render_visibility::Game::native_block_render_visibility` | `HEAD` | Lock-free O(1) cached full-registry block state visibility filter (hides all non-whitelisted blocks, eliminates stray geometry lag). |

---

## Configuration Schema (`config/souvenir.toml`)

```toml
[general]
chat_feedback = true
safe_mode = true
smooth_mono_font = true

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
anti_afk = true
afk_interval = 25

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
outline = true
box = false
fill = false
tracers = false
through_walls = true
nametags = true
show_self = true
inherit_nick_color = true
range = 128.0
line_width = 2.00
fill_alpha = 0.20
color = "#FF5555"
sneak_color = "#FFAA00"

[block_esp]
enabled = false
spawners = true
chests = true
portals = true
sculk = true
special = true
ores = false
box = true
fill = true
tracers = false
through_walls = true
range = 96.0
line_width = 2.00
fill_alpha = 0.20
spawner_color = "#FF5555"
chest_color = "#FFAA00"
portal_color = "#D946EF"
sculk_color = "#00F5FF"
special_color = "#22C55E"
ore_color = "#38BDF8"

[waypoints]
enabled = true
labels = true
coords = true
beacon = true
box = true
tracers = false
through_walls = true
current_world_only = true
nether_sync = true
auto_death = true
max_distance = 0.0
line_width = 2.00
default_color = "#00F5FF"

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
range = 2048.0
line_width = 2.50
elytra_color = "#00F5FF"
ship_color = "#FFAA00"
city_color = "#D946EF"
seed = ""

[new_chunks]
enabled = false
show_new = true
show_old = false
follow_player_y = true
render_y = 0.0
fill = true
outline = true
through_walls = true
range = 256.0
fill_alpha = 0.22
line_width = 2.00
new_color = "#FF4444"
old_color = "#38BDF8"

[boat_fly]
enabled = false
horizontal_speed = 0.90
vertical_speed = 0.45
hover = true
glide_speed = 0.02
lock_yaw = true
anti_kick = true
cancel_fall = true

[timer]
enabled = false
speed = 1.00

[scaffold]
enabled = false
auto_switch = true
safe_walk = true
tower = true
keep_y = false
swing_hand = true
place_delay = 0
```

---

## Building, Testing & Installing (macOS)

### 1. Package & Install `souvenir.hmod`

From the repository root:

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

```bash
rm -rf .horizon && mkdir -p .horizon/sdk
ln -s "$HOME/Library/Application Support/horizon-launcher/native/source/7ec3f5b46c2cd06bff377e8080bffef3e7edff19" .horizon/sdk/api
PATH="$HOME/Library/Application Support/horizon-launcher/rust/1.99.1-aarch64-apple-darwin/bin:$PATH" cargo test --lib
rm -rf .horizon
/Applications/Horizon.app/Contents/MacOS/horizon-launcher native-lock --update-lock .
```

---

## License

MIT — see [LICENSE](LICENSE).
