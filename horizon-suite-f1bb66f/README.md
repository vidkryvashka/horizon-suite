# Horizon Suite (`horizon_suite`)

All-in-one client-side Horizon native utility and render suite for **Horizon Nightly 2026-11-22 (`f1bb66f`, game `26.3`, API `0.2`)**.

## Included Modules & Default Keybinds

All keybinds are rebindable under **Options → Controls**, and all features are configurable live under **Options → Mods → Horizon Suite**:

| Module | Keybind | Features |
|---|---|---|
| **Freecam** | `U` | Detached flying camera (`WASD` / `Space` / `Shift` / `Ctrl`), mouse-wheel speed adjustment, toggleable noclip. |
| **AutoFish** | `K` | Splash-sound + bobber-motion bite detection, auto-recast, configurable reel/recast delays, rod durability protection. |
| **X-Ray** | `X` | Chunk-mesher terrain hiding with live category filters (valuable ores, common ores, spawners, containers, portals, fluids, redstone, structures) and automatic fullbright. |
| **Bridging** | `B` | Client-side reach-around block placement over edges (vanilla `use_item_on` + `swing` packets for multiplayer servers, plus singleplayer fallback and fixed unit-cell obstruction AABB). |
| **Gamma** | `G` | Render-only fullbright with configurable brightness multiplier (`1.0x`–`15.0x`) that preserves your `options.txt` gamma slider and respects server fullbright holds. |
| **NoFog** | `N` | Configurable fog removal with independent toggles for atmospheric/distance, underwater, lava, and powder snow fog (`Hooks::render_fog`). |
| **Player ESP** | `J` | 3D wireframe bounding boxes, translucent box fills, crosshair tracers, see-through-walls toggle (`WorldDepth::ThroughWalls` vs `Tested`), forced name tags, sneaking highlight color, customizable colors, range, line width, fill opacity, and `show_self` toggle for testing in F5/Freecam. |
