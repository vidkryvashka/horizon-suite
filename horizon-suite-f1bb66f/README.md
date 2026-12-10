# Horizon Suite (`horizon_suite`)

All-in-one client-side Horizon native utility and render suite for **Horizon Nightly 2026-11-22 (`f1bb66f`, game `26.3`, API `0.2`)**.

## Config Panel & File Persistence

- Press **Right Shift** in-game (rebindable under **Options → Controls → Open Config Panel**) to open the dedicated **Horizon Suite Panel** with tabs, toggles, draggable sliders, color pickers, and `Save` / `Reload` / `Reset` buttons.
- All settings are automatically saved to and loaded from **`config/horizon_suite.toml`** inside your Horizon game folder (`~/Library/Application Support/horizon/config/horizon_suite.toml`).

## Included Modules & Default Keybinds

| Module | Keybind | Features |
|---|---|---|
| **Config Panel** | `Right Shift` | In-game tabbed GUI panel for configuring every module live and saving/reloading/resetting `config/horizon_suite.toml`. |
| **Freecam** | `U` | Detached flying camera (`WASD` / `Space` / `Shift` / `Ctrl`), mouse-wheel speed adjustment, toggleable noclip. |
| **AutoFish** | `K` | Splash-sound + bobber-motion bite detection, auto-recast, configurable reel/recast delays, rod durability protection. |
| **X-Ray** | `X` | Chunk-mesher terrain hiding with live category filters (valuable ores, common ores, spawners, containers, portals, fluids, redstone, structures) — completely independent of Gamma. |
| **Bridging** | `B` | Client-side reach-around block placement over edges (vanilla `use_item_on` + `swing` packets for multiplayer servers, plus singleplayer fallback and fixed unit-cell obstruction AABB). |
| **Gamma** | `G` | Fullbright lightmap override + configurable brightness multiplier (`1.0x`–`15.0x`) that works on both singleplayer and multiplayer servers without touching `options.txt`. |
| **NoFog** | `N` | Configurable fog removal with independent toggles for atmospheric/distance, underwater, lava, and powder snow fog (`Hooks::render_fog`). |
| **Player ESP** | `J` | 3D wireframe bounding boxes, translucent box fills, crosshair tracers, see-through-walls toggle (`WorldDepth::ThroughWalls` vs `Tested`), forced name tags, sneaking highlight color, customizable RGB colors & presets, range, line width, fill opacity, and `show_self` toggle. |
| **Elytra Finder** | `Y` | Live End Ship / Elytra item frame / End City chunk & entity scanner (works in singleplayer and multiplayer with no seed required), plus optional vanilla seed-based End City grid prediction beyond render distance (auto-reads singleplayer seed or optional `seed` under `[elytra_finder]` in `config/horizon_suite.toml`), 3D highlight boxes, tall sky beacons, crosshair tracers, top-left HUD compass radar, and chat discovery alerts. |
| **Boat Fly** | `V` | Smooth 3D flight while riding boats (`WASD` move, `Space` ascend, `Left Ctrl` descend, `Left Shift` dismount), configurable horizontal/vertical speed, hover/glide modes, camera yaw lock for 360° WASD flight, multiplayer anti-kick, and zero fall damage on landing. |
