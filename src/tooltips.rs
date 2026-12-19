//! Shulker View (9x3 inventory preview when hovering shulker boxes) and
//! Better Tooltips (durability, food/saturation, burn time, composter chance,
//! anvil repair cost, stack info, and container summary).

use mod_api::{Compound, Host, ItemStack, Tag};

pub const SHULKER_COLS: usize = 9;
pub const SHULKER_ROWS: usize = 3;
pub const SHULKER_SLOTS: usize = SHULKER_COLS * SHULKER_ROWS;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShulkerViewSettings {
    pub enabled: bool,
    /// Show the 9x3 preview box even when a Shulker Box is empty.
    pub show_empty: bool,
    /// Show item stack counts and durability bars on previewed items.
    pub show_decorations: bool,
    /// Tint the preview box accent bar with the Shulker Box's dye color.
    pub color_tint: bool,
}

impl Default for ShulkerViewSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            show_empty: false,
            show_decorations: true,
            color_tint: true,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BetterTooltipsSettings {
    pub enabled: bool,
    /// Show exact `remaining / max (pct%)` durability on damageable items.
    pub show_durability: bool,
    /// Show food hunger points & saturation on edible items.
    pub show_food: bool,
    /// Show furnace fuel burn duration & smeltable item count.
    pub show_burn_time: bool,
    /// Show composter fill chance percentage.
    pub show_compost: bool,
    /// Show anvil prior-work repair cost when present.
    pub show_repair_cost: bool,
    /// Show max stack size and container occupancy summary.
    pub show_stack_info: bool,
}

impl Default for BetterTooltipsSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            show_durability: true,
            show_food: true,
            show_burn_time: true,
            show_compost: true,
            show_repair_cost: true,
            show_stack_info: true,
        }
    }
}

/// Returns true if the item identifier is any vanilla or dyed Shulker Box.
pub fn is_shulker_box_id(item_id: &str) -> bool {
    let name = item_id.strip_prefix("minecraft:").unwrap_or(item_id);
    name == "shulker_box" || name.ends_with("_shulker_box")
}

/// Returns an RGB accent color (`0x00RRGGBB`) matching the Shulker Box's dye color.
pub fn shulker_accent_rgb(item_id: &str) -> u32 {
    let name = item_id.strip_prefix("minecraft:").unwrap_or(item_id);
    match name.strip_suffix("_shulker_box") {
        Some("white") => 0x00F1_F5F9,
        Some("orange") => 0x00F9_7316,
        Some("magenta") => 0x00D9_46EF,
        Some("light_blue") => 0x0038_BDF8,
        Some("yellow") => 0x00FA_CC15,
        Some("lime") => 0x0084_CC16,
        Some("pink") => 0x00F4_72B6,
        Some("gray") => 0x0064_748B,
        Some("light_gray") => 0x00CB_D5E1,
        Some("cyan") => 0x0006_B6D4,
        Some("purple") => 0x00A8_55F7,
        Some("blue") => 0x003B_82F6,
        Some("brown") => 0x00A1_6207,
        Some("green") => 0x0022_C55E,
        Some("red") => 0x00EF_4444,
        Some("black") => 0x0047_5569,
        _ => 0x00A8_55F7, // Classic Shulker purple
    }
}

/// Looks up a key in an NBT `Compound` by UTF-8 string name.
pub fn nbt_get<'a>(compound: &'a Compound, key: &str) -> Option<&'a Tag> {
    compound
        .iter()
        .find(|(k, _)| k.to_string_lossy() == key)
        .map(|(_, v)| v)
}

pub fn nbt_as_i64(tag: &Tag) -> Option<i64> {
    match tag {
        Tag::Byte(v) => Some(i64::from(*v)),
        Tag::Short(v) => Some(i64::from(*v)),
        Tag::Int(v) => Some(i64::from(*v)),
        Tag::Long(v) => Some(*v),
        _ => None,
    }
}

pub fn nbt_as_f64(tag: &Tag) -> Option<f64> {
    match tag {
        Tag::Byte(v) => Some(f64::from(*v)),
        Tag::Short(v) => Some(f64::from(*v)),
        Tag::Int(v) => Some(f64::from(*v)),
        Tag::Long(v) => Some(*v as f64),
        Tag::Float(bits) => {
            let v = f64::from(f32::from_bits(*bits));
            v.is_finite().then_some(v)
        }
        Tag::Double(bits) => {
            let v = f64::from_bits(*bits);
            v.is_finite().then_some(v)
        }
        _ => None,
    }
}

/// Decodes a Shulker Box's `minecraft:container` NBT component into 27 slots.
pub fn extract_shulker_slots(host: &dyn Host, stack: &ItemStack) -> [Option<ItemStack>; SHULKER_SLOTS] {
    let mut slots: [Option<ItemStack>; SHULKER_SLOTS] = std::array::from_fn(|_| None);
    let Some(components) = stack.components() else {
        return slots;
    };
    let Some(Tag::List(entries)) = nbt_get(components.as_nbt(), "minecraft:container") else {
        return slots;
    };
    for entry in entries {
        let Tag::Compound(entry_cmp) = entry else {
            continue;
        };
        let Some(slot_idx) = nbt_get(entry_cmp, "slot")
            .and_then(nbt_as_i64)
            .and_then(|s| usize::try_from(s).ok())
            .filter(|&s| s < SHULKER_SLOTS)
        else {
            continue;
        };
        let Some(Tag::Compound(item_cmp)) = nbt_get(entry_cmp, "item") else {
            continue;
        };
        if let Some(decoded) =
            ItemStack::from_saved_nbt(host, item_cmp).or_else(|| ItemStack::from_nbt(host, item_cmp))
            && decoded.count() > 0
        {
            slots[slot_idx] = Some(decoded);
        }
    }
    slots
}

/// Counts occupied slots and total item count inside a Shulker Box component without registry lookups.
pub fn shulker_occupancy_from_nbt(stack: &ItemStack) -> Option<(usize, u32)> {
    let components = stack.components()?;
    let Tag::List(entries) = nbt_get(components.as_nbt(), "minecraft:container")? else {
        return None;
    };
    let mut occupied = 0usize;
    let mut total_items = 0u32;
    for entry in entries {
        let Tag::Compound(entry_cmp) = entry else {
            continue;
        };
        let Some(Tag::Compound(item_cmp)) = nbt_get(entry_cmp, "item") else {
            continue;
        };
        let count = nbt_get(item_cmp, "count")
            .and_then(nbt_as_i64)
            .unwrap_or(1)
            .clamp(0, 999) as u32;
        if count > 0 {
            occupied += 1;
            total_items = total_items.saturating_add(count);
        }
    }
    Some((occupied, total_items))
}

/// Extracts `(nutrition, saturation)` from an item's `minecraft:food` component (patch or default).
pub fn extract_food_info(host: &dyn Host, stack: &ItemStack) -> Option<(i32, f32)> {
    let from_tag = |tag: &Tag| -> Option<(i32, f32)> {
        let Tag::Compound(cmp) = tag else {
            return None;
        };
        let nutrition = nbt_get(cmp, "nutrition").and_then(nbt_as_i64)? as i32;
        let saturation = nbt_get(cmp, "saturation").and_then(nbt_as_f64).unwrap_or(0.0) as f32;
        (nutrition > 0 || saturation > 0.0).then_some((nutrition, saturation))
    };

    if let Some(components) = stack.components()
        && let Some(tag) = nbt_get(components.as_nbt(), "minecraft:food")
    {
        return from_tag(tag);
    }
    let default_tag = host.item_default_component(stack.item(), "minecraft:food")?;
    from_tag(&default_tag)
}

/// Extracts effective max durability (`minecraft:max_damage` override or item default).
pub fn effective_max_damage(host: &dyn Host, stack: &ItemStack) -> Option<u32> {
    if let Some(components) = stack.components()
        && let Some(tag) = nbt_get(components.as_nbt(), "minecraft:max_damage")
        && let Some(v) = nbt_as_i64(tag)
        && v > 0
    {
        return Some(v as u32);
    }
    host.max_damage(stack.item()).filter(|&m| m > 0)
}

/// Extracts anvil `minecraft:repair_cost` if present and > 0.
pub fn extract_repair_cost(stack: &ItemStack) -> Option<i32> {
    let components = stack.components()?;
    let cost = nbt_get(components.as_nbt(), "minecraft:repair_cost")
        .and_then(nbt_as_i64)? as i32;
    (cost > 0).then_some(cost)
}

/// Returns true if the stack has `minecraft:unbreakable` set.
pub fn is_unbreakable(stack: &ItemStack) -> bool {
    stack
        .components()
        .and_then(|c| nbt_get(c.as_nbt(), "minecraft:unbreakable"))
        .is_some()
}

/// Formatted better-tooltip line: `(text, hex_color)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TooltipLineSpec {
    pub text: String,
    pub hex_color: &'static str,
}

/// Pure formatter for durability tooltip line + color coding.
pub fn format_durability_line(damage: u32, max_damage: u32, unbreakable: bool) -> Option<TooltipLineSpec> {
    if unbreakable {
        return Some(TooltipLineSpec {
            text: "Durability: Unbreakable".to_owned(),
            hex_color: "#38BDF8",
        });
    }
    if max_damage == 0 {
        return None;
    }
    let rem = max_damage.saturating_sub(damage);
    let pct = ((f64::from(rem) / f64::from(max_damage)) * 100.0).round() as u32;
    let hex_color = if pct >= 60 {
        "#22C55E"
    } else if pct >= 25 {
        "#FACC15"
    } else {
        "#EF4444"
    };
    Some(TooltipLineSpec {
        text: format!("Durability: {rem} / {max_damage} ({pct}%)"),
        hex_color,
    })
}

/// Pure formatter for food nutrition & saturation line.
pub fn format_food_line(nutrition: i32, saturation: f32) -> TooltipLineSpec {
    let shanks = f64::from(nutrition) * 0.5;
    TooltipLineSpec {
        text: format!("Food: +{shanks:.1} hunger  |  +{saturation:.1} sat"),
        hex_color: "#FB923C",
    }
}

/// Pure formatter for furnace fuel burn duration (`200` ticks = 1 item smelted, 10s).
pub fn format_burn_time_line(burn_ticks: i32) -> Option<TooltipLineSpec> {
    if burn_ticks <= 0 {
        return None;
    }
    let secs = f64::from(burn_ticks) / 20.0;
    let items = f64::from(burn_ticks) / 200.0;
    Some(TooltipLineSpec {
        text: format!("Fuel: {secs:.1}s ({items:.2} items)"),
        hex_color: "#F59E0B",
    })
}

/// Pure formatter for composter fill chance (`0.0..=1.0`).
pub fn format_compost_line(chance: f32) -> Option<TooltipLineSpec> {
    if !chance.is_finite() || chance <= 0.0 {
        return None;
    }
    let pct = (chance * 100.0).round() as i32;
    Some(TooltipLineSpec {
        text: format!("Compost Chance: {pct}%"),
        hex_color: "#84CC16",
    })
}

/// Builds all configured Better Tooltips lines for an item stack.
pub fn build_better_tooltip_lines(
    host: &dyn Host,
    stack: &ItemStack,
    cfg: BetterTooltipsSettings,
) -> Vec<TooltipLineSpec> {
    if !cfg.enabled || stack.count() == 0 {
        return Vec::new();
    }
    let mut lines = Vec::new();
    let item_id = stack.item().id(host);

    if cfg.show_durability {
        let unbreakable = is_unbreakable(stack);
        if unbreakable {
            if let Some(spec) = format_durability_line(0, 0, true) {
                lines.push(spec);
            }
        } else if let Some(max_dmg) = effective_max_damage(host, stack)
            && let Some(spec) = format_durability_line(stack.damage(), max_dmg, false)
        {
            lines.push(spec);
        }
    }

    if cfg.show_food
        && let Some((nutrition, saturation)) = extract_food_info(host, stack)
    {
        lines.push(format_food_line(nutrition, saturation));
    }

    if cfg.show_burn_time
        && let Some(ticks) = host.item_burn_time(stack.item())
        && let Some(spec) = format_burn_time_line(ticks)
    {
        lines.push(spec);
    }

    if cfg.show_compost
        && let Some(chance) = host.item_compost_chance(stack.item())
        && let Some(spec) = format_compost_line(chance)
    {
        lines.push(spec);
    }

    if cfg.show_repair_cost
        && let Some(cost) = extract_repair_cost(stack)
    {
        lines.push(TooltipLineSpec {
            text: format!("Anvil Repair Cost: {cost} lvl"),
            hex_color: "#C084FC",
        });
    }

    if cfg.show_stack_info {
        if is_shulker_box_id(&item_id) {
            if let Some((occupied, total)) = shulker_occupancy_from_nbt(stack) {
                lines.push(TooltipLineSpec {
                    text: format!("Contents: {occupied}/{SHULKER_SLOTS} slots ({total} items)"),
                    hex_color: "#38BDF8",
                });
            }
        } else if let Some(max_stack) = host.max_stack_size(stack.item())
            && max_stack > 1
        {
            lines.push(TooltipLineSpec {
                text: format!("Max Stack: {max_stack}  |  {item_id}"),
                hex_color: "#94A3B8",
            });
        } else {
            lines.push(TooltipLineSpec {
                text: item_id,
                hex_color: "#94A3B8",
            });
        }
    }

    lines
}

/// Computes the screen-clamped top-left `[x, y]` for the 9x3 Shulker View preview box
/// positioned cleanly above (or below/beside) the cursor tooltip anchor.
pub fn compute_shulker_box_origin(
    anchor_x: f32,
    anchor_y: f32,
    box_w: f32,
    box_h: f32,
    screen_w: f32,
    screen_h: f32,
) -> [f32; 2] {
    let mut x = anchor_x + 12.0;
    if x + box_w > screen_w - 6.0 {
        x = (anchor_x - box_w - 12.0).max(6.0);
    }
    let mut y = anchor_y - box_h - 10.0;
    if y < 6.0 {
        y = (anchor_y + 22.0).min((screen_h - box_h - 6.0).max(6.0));
    }
    [x.clamp(6.0, (screen_w - box_w - 6.0).max(6.0)).floor(), y.floor()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_all_shulker_box_ids_and_colors() {
        assert!(is_shulker_box_id("minecraft:shulker_box"));
        assert!(is_shulker_box_id("minecraft:cyan_shulker_box"));
        assert!(is_shulker_box_id("minecraft:red_shulker_box"));
        assert!(!is_shulker_box_id("minecraft:chest"));
        assert!(!is_shulker_box_id("minecraft:shulker_shell"));
        assert_eq!(shulker_accent_rgb("minecraft:red_shulker_box"), 0x00EF_4444);
        assert_eq!(shulker_accent_rgb("minecraft:shulker_box"), 0x00A8_55F7);
    }

    #[test]
    fn formats_durability_food_fuel_and_compost_tooltips() {
        let high = format_durability_line(100, 1561, false).unwrap();
        assert_eq!(high.text, "Durability: 1461 / 1561 (94%)");
        assert_eq!(high.hex_color, "#22C55E");

        let low = format_durability_line(1450, 1561, false).unwrap();
        assert_eq!(low.hex_color, "#EF4444");

        let unb = format_durability_line(0, 0, true).unwrap();
        assert_eq!(unb.text, "Durability: Unbreakable");

        let food = format_food_line(8, 12.8);
        assert_eq!(food.text, "Food: +4.0 hunger  |  +12.8 sat");

        let fuel = format_burn_time_line(1600).unwrap();
        assert_eq!(fuel.text, "Fuel: 80.0s (8.00 items)");

        let comp = format_compost_line(0.65).unwrap();
        assert_eq!(comp.text, "Compost Chance: 65%");
    }

    #[test]
    fn clamps_shulker_preview_box_inside_viewport() {
        let [x, y] = compute_shulker_box_origin(620.0, 20.0, 174.0, 76.0, 640.0, 360.0);
        assert!(x >= 6.0 && x + 174.0 <= 634.0);
        assert!(y >= 6.0 && y + 76.0 <= 354.0);
    }
}
