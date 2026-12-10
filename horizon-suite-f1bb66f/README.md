# Horizon Suite (`horizon_suite`) — v1.3.0

All-in-one client-side native utility and render suite for **Horizon Nightly 2026-11-22 (`f1bb66f`, game `26.3`, API `0.2`)**.

Marked `side = "client"` — works in both **singleplayer** and **multiplayer** without requiring server-side installation.

---

## Config Panel & Persistent Settings

- Press **`Right Shift`** in-game (rebindable under **Options → Controls → Horizon Suite → Open Config Panel**) to open the tabbed **Horizon Suite Panel** with live toggles, sliders, color presets, and `Save` / `Reload` / `Reset` buttons.
- Settings are automatically saved to and loaded from **`<game_folder>/config/horizon_suite.toml`** (on macOS: `~/Library/Application Support/horizon/config/horizon_suite.toml`).

---

## Modules & Default Keybinds

| Module | Default Key | Highlights |
|---|---|---|
| **Config Panel** | `Right Shift` | Tabbed dark-glass in-game GUI for live configuration and TOML save/reload/reset. |
| **Freecam** | `U` | Detached flying camera (`WASD`, `Space` up, `Left Shift` down, `Left Ctrl` `2x` boost, mouse-wheel speed scaling) with toggleable noclip. |
| **AutoFish** | `K` | Splash-sound + bobber-motion bite detection, auto-recast, configurable reel/recast tick delays, and rod durability protection. |
| **X-Ray** | `X` | Chunk-mesher block hiding with live category filters (valuable ores, common ores, spawners, containers, portals, fluids, redstone, structures) — completely independent of Gamma. |
| **Bridging** | `B` | Client-side reach-around block placement over edges (vanilla `use_item_on` + `swing` packets for multiplayer servers, plus singleplayer fallback and unit-cell obstruction checks). |
| **Gamma** | `G` | Fullbright lightmap override and configurable brightness multiplier (`1.0x`–`15.0x`) for singleplayer and multiplayer without touching `options.txt`. |
| **NoFog** | `N` | Independent fog removal toggles for atmospheric/distance, underwater, lava, and powder snow fog. |
| **Player ESP** | `J` | 3D wireframe boxes, translucent fills, crosshair tracers, see-through-walls toggle, forced name tags, sneaking highlight color, customizable RGB colors, range (`16`–`256`), line width, fill alpha, and `Show Self`. |
| **Elytra Finder** | `Y` | Live End Ship / Elytra item frame / End City chunk & entity scanner (no seed required), optional vanilla seed-based End City grid prediction beyond render distance, 3D boxes, sky beacons, tracers, top-left HUD compass radar, and chat discovery alerts. |
| **Boat Fly** | `V` | Smooth 3D flight while riding boats (`WASD` move, `Space` ascend, `Left Ctrl` descend, `Left Shift` dismount), configurable horizontal (`0.10`–`4.00 b/t`) and vertical (`0.05`–`2.00 b/t`) speeds, hover/glide modes, camera yaw lock, multiplayer anti-kick, and zero fall damage. |

---

## Configuration Schema (`config/horizon_suite.toml`)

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

## Build & Install (macOS)

```bash
/Applications/Horizon.app/Contents/MacOS/horizon-launcher native-lock --update-lock .
mkdir -p target/horizon-mod
rm -f target/horizon-mod/horizon_suite.hmod
zip -rq target/horizon-mod/horizon_suite.hmod \
  horizon-mod.toml Cargo.toml Cargo.lock LICENSE README.md assets src -x "*.DS_Store"
cp target/horizon-mod/horizon_suite.hmod \
  "$HOME/Library/Application Support/horizon/horizon-native-mods/horizon_suite.hmod"
/Applications/Horizon.app/Contents/MacOS/horizon-launcher native-build \
  --instance Horizon --trust-native-code
```

---

## License

MIT — see [LICENSE](LICENSE).
