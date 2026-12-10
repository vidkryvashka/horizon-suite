# AutoFish for Horizon

A pure `horizon-mod-api` client mod for [Horizon](https://github.com/horizon-rust/horizon) (Nightly 2026-11-22 · `f1bb66f`). Cast your fishing rod once and AutoFish automatically reels in catches when your bobber splashes and recasts the line.

Uses **no mixins** — only official `horizon-mod-api` hooks (`play_sound`, `interaction_key_mapping_triggered`, `client_tick_post`, `client_disconnecting`, `client_level_unload`).

## Features

- **Multiplayer-safe bite detection**: locks onto your newly cast `minecraft:fishing_bobber` entity and matches `entity.fishing_bobber.splash` sounds to your bobber so nearby players' splashes are ignored.
- **Bobber motion fallback**: optionally detects sudden downward bobber plunges after the bobber has settled on water (works even with muted game audio).
- **Automatic recasting**: reels in after a configurable delay and recasts cleanly once the bobber clears.
- **Rod durability protection**: stops recasting and alerts you in local chat before your fishing rod breaks.

## Controls

| Input | Action |
|---|---|
| **K** | Toggle AutoFish on or off (rebindable in Options → Controls) |
| Right click | Cast or manually reel in as usual |

## Settings

Open **Options → Mods → AutoFish**:

| Setting | Default | Description |
|---|---|---|
| Enabled | On | Master on/off switch (synced with the toggle key) |
| Auto recast | On | Automatically cast again after reeling in a fish |
| Reel delay (ticks) | 2 | Ticks to wait after a bite before reeling in (0–10) |
| Recast delay (ticks) | 15 | Ticks to wait after reeling in before recasting (5–60) |
| Protect fishing rod | On | Stop recasting when remaining rod durability is low |
| Minimum rod durability | 5 | Remaining uses to preserve (1–20) |
| Detect bobber motion | On | Also detect bites from bobber downward plunge |
| Chat status messages | On | Show toggle and low-durability messages in local chat |

## License

MIT. See [LICENSE](LICENSE).
