# Souvenir (`souvenir`) — v1.7.0

All-in-one client-side native utility and render client for **Horizon Nightly 2026-11-22 (`f1bb66f`, game `26.3`, API `0.2`)**.

Marked `side = "client"` — works in both **singleplayer** and **multiplayer** without requiring server-side installation.

---

## Config Panel & Persistent Settings

- Press your configured menu key (default **`Right Shift`**, rebindable under **Options → Controls → Souvenir → Open Config Panel**) to open the categorized **Souvenir Panel** (**General**, **RENDER**, **MOVEMENT**, and **INTERACTION** sections).
- All sidebar badges, toggle labels, General key summaries, and the footer close hint update **live** whenever you rebind any key in Minecraft's Controls menu.
- Settings are automatically saved to and loaded from **`<game_folder>/config/souvenir.toml`** (on macOS: `~/Library/Application Support/horizon/config/souvenir.toml`), with automatic migration from legacy `config/horizon_suite.toml` if present.

---

## Modules & Default Keybinds

### General
| Module | Default Key | Highlights |
|---|---|---|
| **Config Panel** | `Right Shift` | Categorized dark-glass in-game GUI (**Render** / **Movement** / **Interaction**) with live keybind sync, toggles, sliders, color presets, and `Save` / `Reload` / `Reset` buttons. |

### Render
| Module | Default Key | Highlights |
|---|---|---|
| **X-Ray** | `X` | Lock-free O(1) full-registry chunk-mesher filter with automatic Distant Terrain / LOD suppression (no unfiltered far blocks or LOD lag), live category toggles, and Sculk Shrieker detection — independent of Gamma. |
| **Gamma** | `G` | Fullbright lightmap override and configurable brightness multiplier (`1.0x`–`15.0x`) for singleplayer and multiplayer without touching `options.txt`. |
| **NoFog** | `N` | Independent fog removal toggles for atmospheric/distance, underwater, lava, and powder snow fog. |
| **Player ESP** | `J` | Native glowing player silhouette outlines (`entity_outline`), self-view enabled by default (`Show Self` in F5 / Freecam), forced name tags, sneaking highlight color, optional boxes/fills/tracers, and range (`16`–`256`). |
| **Block ESP** | `R` | Configurable 3D highlights (wireframe boxes, translucent fills, optional tracers, see-through-walls, range `16`–`256`) with per-category toggles & RGB colors for **Spawners/Vaults**, **Chests/Storage** (chests, ender chests, barrels, shulkers, pots), **End & Nether Portals**, **Sculk/Ancient City** (shriekers, catalysts, reinforced deepslate), **Rare/Special** (beacons, amethyst, suspicious sand/gravel, creaking hearts), and optional **Valuable Ores**. |
| **Waypoints** | `M` / `P` | 3D horizon-clamped beacons, marker boxes, screen-projected floating name/distance/coord labels, Nether/Overworld `x8` sync, Auto Death Waypoint, in-panel name input & waypoint manager, `.wp` client chat commands (`.wp add|del|toggle|list|backup|restore`), persistent `config/souvenir/waypoints.toml`, automatic rolling backup (`waypoints-backup.toml`), human-readable coordinate ledger (`coords-backup.txt`), and timestamped snapshots (`config/souvenir/backups/`). |
| **Elytra Finder** | `Y` | Long-range (`128`–`5000` blk, default `2048`) End Ship / Elytra item frame / End City scanner, automatic singleplayer integrated-server seed prediction (+ optional manual MP `seed`), far-clip projected 3D beacons/boxes/tracers, top-left HUD compass radar, and chat discovery alerts. |
| **NewChunks** | `H` | Highlights newly generated chunks (live flowing water/lava `BlockUpdate` / `SectionBlocksUpdate`) vs previously visited chunks (pre-existing flowing fluids in loaded chunks) with configurable Y plane, range (`64`–`1024`), fill opacity, outline width, and RGB colors. |

### Movement
| Module | Default Key | Highlights |
|---|---|---|
| **Timer** | `Z` | Client-side game tick speed multiplier (`0.10x`–`5.00x`, `2.0`–`100.0` TPS) via `Hooks::tick_target_millis`. |
| **Scaffold** | `O` | Automatic block placement beneath your feet while moving, diagonal bridging, or towering (`Space`), with hotbar auto-switch, Safe Walk edge-sneak, Keep-Y height lock, hand swing, and placement cooldown. |
| **Boat Fly** | `V` | Smooth 3D flight while riding boats (`WASD` move, `Space` ascend, `Left Ctrl` descend, `Left Shift` dismount), configurable horizontal (`0.10`–`4.00 b/t`) and vertical (`0.05`–`2.00 b/t`) speeds, hover/glide modes, camera yaw lock, multiplayer anti-kick, and zero fall damage. |
| **Freecam** | `U` | Detached flying camera (`WASD`, `Space` up, `Left Shift` down, `Left Ctrl` `2x` boost, mouse-wheel speed scaling) with toggleable noclip. |

### Interaction
| Module | Default Key | Highlights |
|---|---|---|
| **AutoFish** | `K` | Splash-sound + bobber-motion bite detection, auto-recast, configurable reel/recast tick delays, rod durability protection, and **Anti-AFK** (subtle, zero-drift symmetric left/right micro-strafes on a configurable `10`–`120s` interval). |
| **Bridging** | `B` | Client-side reach-around block placement over edges (vanilla `use_item_on` + `swing` packets for multiplayer servers, plus singleplayer fallback and unit-cell obstruction checks). |

---

## Configuration Schema (`config/souvenir.toml`)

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

## Build & Install (macOS)

```bash
/Applications/Horizon.app/Contents/MacOS/horizon-launcher native-lock --update-lock .
mkdir -p target/horizon-mod
rm -f target/horizon-mod/souvenir.hmod
zip -rq target/horizon-mod/souvenir.hmod \
  horizon-mod.toml Cargo.toml Cargo.lock LICENSE README.md assets src -x "*.DS_Store"
cp target/horizon-mod/souvenir.hmod \
  "$HOME/Library/Application Support/horizon/horizon-native-mods/souvenir.hmod"
/Applications/Horizon.app/Contents/MacOS/horizon-launcher native-build \
  --instance Horizon --trust-native-code
```

---

## License

MIT — see [LICENSE](LICENSE).
