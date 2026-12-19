# Updating Souvenir to a New Horizon Release

Because **Souvenir** uses native client mixins (`[[native.mixin]]`) and internal field bridges (`[[native.bridge]]`), Horizon pins it to an **exact Horizon commit** so the game never loads mismatched engine hooks. Follow this guide whenever a new Horizon nightly or release is published.

---

## 1. Install the New Horizon Release

Open Horizon Launcher and update, or run via CLI (macOS):

```bash
/Applications/Horizon.app/Contents/MacOS/horizon-launcher update
/Applications/Horizon.app/Contents/MacOS/horizon-launcher versions --installed
```

Note the new release tag, e.g. `nightly-2026-12-13-7ec3f5b`.

---

## 2. Inspect the New Release's SDK Metadata

Horizon stores the exact commit hash, game version, API version, mixins revision, and API changelog under `~/Library/Application Support/horizon-launcher/native/sdk/`.

Run this command (replacing `TAG` with the new release tag, or letting it pick the newest one automatically):

```bash
SDK_DIR="$HOME/Library/Application Support/horizon-launcher/native/sdk"
TAG=$(ls -t "$SDK_DIR/versions" | grep -v '\.proof$' | head -n 1)
COMMIT=$(cat "$SDK_DIR/versions/$TAG")
echo "Tag:    $TAG"
echo "Commit: $COMMIT"

python3 - "$SDK_DIR/$COMMIT/sdk.json" <<'PY'
import json, sys
d = json.load(open(sys.argv[1]))
print("game       =", d["build"]["game"])
print("horizon    =", d["build"]["commit"])
print("date       =", d["build"]["date"])
print("api        =", d["content_api"])
print("mixins     =", d["mixins"]["rev"])
print("rust       =", d["toolchain"]["rust"])
print("surface    =", d["surface"].get("source"), "| changes:", len(d["surface"].get("changes", [])))
for c in d["surface"].get("changes", [])[:30]:
    print("  -", c)
PY
```

> **Tip**: If `sdk.json` is not present yet for the new tag, launch the new version once or run `horizon-launcher native-build --instance Horizon --update --trust-native-code` so the launcher fetches its SDK metadata.

---

## 3. Update Manifest & Version Numbers

1. **`horizon-mod.toml`**:
   - Update `version` (e.g. `"1.8.0"` → `"1.9.0"`).
   - Update `api` if `content_api` changed (e.g. `"0.2"`).
   - Update `[native]` with the exact values printed in Step 2:
     ```toml
     [native]
     game = "<build.game>"
     horizon = "<build.commit>"
     mixins = "<mixins.rev>"
     ```
2. **`Cargo.toml`**:
   - Match `version` to `horizon-mod.toml`.
   - Keep `edition = "2024"` (do **not** set this to a calendar year; Rust editions are `2021`, `2024`, etc.).
3. **`src/panel.rs`**:
   - Update `pub const SUITE_VERSION: &str = "<version>";`.
4. **`README.md`**:
   - Update the version & Horizon compatibility line at the top.

---

## 4. Refresh `Cargo.lock`, Package, and Build Against Horizon

From the repository root:

```bash
# 1. Regenerate Horizon's clean registry-only Cargo.lock
/Applications/Horizon.app/Contents/MacOS/horizon-launcher native-lock --update-lock .

# 2. Package souvenir.hmod
mkdir -p target/horizon-mod
rm -f target/horizon-mod/souvenir.hmod
zip -rq target/horizon-mod/souvenir.hmod \
  horizon-mod.toml Cargo.toml Cargo.lock LICENSE README.md assets src \
  -x "*.DS_Store"

# 3. Install into your Horizon instance's native mods folder
cp target/horizon-mod/souvenir.hmod \
  "$HOME/Library/Application Support/horizon/horizon-native-mods/souvenir.hmod"

# 4. Build all installed native mods for the instance
/Applications/Horizon.app/Contents/MacOS/horizon-launcher native-build \
  --instance Horizon --trust-native-code
```

> **Note**: Do **not** pass a single-mod folder path to `native-build` if you want Horizon to keep all other installed native mods compiled alongside `souvenir`. The first build on a brand-new Horizon release downloads the prebuilt engine tools and extracts Horizon's source to `~/Library/Application Support/horizon-launcher/native/source/<COMMIT>/`.

---

## 5. Run the Rust Unit Test Suite Against the New SDK

Once Step 4 has extracted `native/source/<COMMIT>`, run the full pure-Rust unit test suite with Horizon's bundled Rust toolchain:

```bash
COMMIT=$(grep -E '^horizon = ' horizon-mod.toml | cut -d'"' -f2)
RUST_BIN=$(ls -d "$HOME/Library/Application Support/horizon-launcher/rust"/*/bin | head -n 1)

rm -rf .horizon && mkdir -p .horizon/sdk
ln -s "$HOME/Library/Application Support/horizon-launcher/native/source/$COMMIT" .horizon/sdk/api
PATH="$RUST_BIN:$PATH" cargo test --lib
rm -rf .horizon

# Re-sync Cargo.lock after local cargo test
/Applications/Horizon.app/Contents/MacOS/horizon-launcher native-lock --update-lock .
```

If all tests pass, re-run Step 4 (steps 2–4) if you made any code fixes.

---

## 6. Fixing Breakages When Horizon Changes Internals

If `native-build` fails, inspect the full compiler output in:

```bash
cat "$HOME/Library/Application Support/horizon-launcher/native/build.log"
```

Common categories of breaking changes and where to fix them:

| Error Type | Where to Inspect | What to Update |
|---|---|---|
| **`mod_api` hook or type signature changed** | `sdk.json` (`surface.changes`) and `native/source/<COMMIT>/crates/horizon-mod-api/` | Update hook signatures / method calls in `src/lib.rs` (and `src/bridging/support.rs`). |
| **`[[native.bridge]]` field renamed or moved** | `native/source/<COMMIT>/crates/horizon-client/src/game/` | Update `target` / `member` in `horizon-mod.toml` (`settings`, `renderer`, `world`, `item_frames`, `pack`, `dim`, `level`, `remote`, `integrated`, `yaw`, `inventory`) and matching calls in `src/mixins/*.rs`. |
| **`[[native.mixin]]` target or selector not found** | `native/source/<COMMIT>/crates/horizon-client/src/game/` | Check the 6 mixin targets in `horizon-mod.toml` and their helpers in `src/mixins/`:<br>• `turn` → `perspective::Game::turn_player`<br>• `fullbright` → `render_tick::Game::tick_frame_visuals` (`self.hold_fullbright`)<br>• `boatfly` → `boats::Game::tick_boat` (`b.take_movement`)<br>• `newchunks` → `remote::Game::server_block`<br>• `xray_lod` → `render_settings::Game::far_terrain_choice`<br>• `xray_visibility` → `native_hooks::block_render_visibility::Game::native_block_render_visibility` |
| **Mixin `bindings` type mismatch** | Target function parameters/locals in `horizon-client` | Update `bindings` types/names in `horizon-mod.toml` and the helper function signature in `src/mixins/<id>.rs`. |
| **Launcher skips `souvenir` ("works on another version only")** | `horizon-mod.toml` `[native]` section | Verify `horizon` matches the exact 40-char commit in `native/sdk/versions/<TAG>`, and repackage + copy `souvenir.hmod` before running `native-build`. |
