fn newchunks(game: &Game<'_>, pos: [i32; 3], state: i32) {
    if state < 0 || !mod_horizon_suite::newchunks_active() {
        return;
    }

    static FLUID_TABLE: std::sync::Mutex<Option<(usize, Vec<bool>)>> = std::sync::Mutex::new(None);
    let registry = game.__horizon_mixins_horizon_suite_pack().assets.registry;
    let reg_ptr = registry as *const _ as usize;

    let Ok(mut guard) = FLUID_TABLE.lock() else {
        return;
    };
    let rebuild = match guard.as_ref() {
        Some((ptr, vec)) => *ptr != reg_ptr || vec.len() != registry.len(),
        None => true,
    };
    if rebuild {
        let len = registry.len();
        let mut table = vec![false; len];
        for (idx, slot) in table.iter_mut().enumerate() {
            if let Some(st) = registry.state(horizon_world::registry::BlockStateId(idx as u32)) {
                let level = st.properties.get("level").map(|s| s.as_str());
                *slot = mod_horizon_suite::newchunks_is_flowing_fluid(&st.name, level);
            }
        }
        *guard = Some((reg_ptr, table));
    }
    let is_flowing = guard
        .as_ref()
        .and_then(|(_, vec)| vec.get(state as usize).copied())
        .unwrap_or(false);
    drop(guard);

    if is_flowing {
        mod_horizon_suite::notify_newchunks_fluid_update(pos[0] >> 4, pos[2] >> 4);
    }
}
