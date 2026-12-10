# X-Ray for Horizon

A native client mod for [Horizon](https://github.com/horizon-rust/horizon) (Nightly 2026-11-22 · `f1bb66f`). Uses Horizon's official chunk-mesher visibility hook (`BlockPart::block_render_visibility` + `ClientHost::refresh_render_visibility`) to hide terrain blocks at mesh time with zero per-frame overhead, paired with automatic fullbright so buried ores are brightly lit underground.

## Controls

| Input | Action |
|---|---|
| **X** | Toggle X-Ray on or off (rebindable in Options → Controls) |

## Settings

Open **Options → Mods → X-Ray** (changes apply live while X-Ray is on):

| Setting | Default | Description |
|---|---|---|
| Enabled | Off | Master on/off switch (synced with the **X** keybind) |
| Auto fullbright | On | Boosts gamma to 1500% while X-Ray is on (respects server limits and restores your normal brightness on exit) |
| Show valuable ores | On | Diamond, Emerald, Ancient Debris, Gold, Lapis, Redstone, Gilded Blackstone |
| Show common ores | On | Iron, Copper, Coal, Nether Quartz, Raw Ore blocks, and modded `*_ore` blocks |
| Show spawners & vaults | On | Monster Spawner, Trial Spawner, Vault, Budding Amethyst, Suspicious Sand/Gravel, Creaking Heart |
| Show chests & containers | On | Chests, Ender Chest, Barrels, Shulker Boxes, Decorated Pots, Hoppers, Furnaces, Bookshelves |
| Show portals & rare blocks | On | End/Nether Portals, Crying Obsidian, Beacons, Conduits, Enchanting Tables, Anvils, Dragon Egg |
| Show lava & water | Off | Keep lava and water visible so you can spot lava pockets |
| Show redstone & rails | Off | Show redstone components, TNT, sculk sensors/shriekers, and rails |
| Show mineshaft & stronghold hints | Off | Show torches, cobwebs, planks, fences, stone bricks, iron bars, and reinforced deepslate |
| Chat status messages | On | Show toggle confirmation in local chat |

## License

MIT. See [LICENSE](LICENSE).
