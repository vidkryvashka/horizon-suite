fn xray_visibility(game: &Game<'_>, state: BlockStateId, hidden: &mut bool) {
    let settings_bits = mod_horizon_suite::xray_settings_bits();
    if (settings_bits & mod_horizon_suite::XRAY_BIT_ENABLED) == 0 {
        return;
    }

    thread_local! {
        static XRAY_TABLE: std::cell::RefCell<Option<(usize, Vec<u16>)>> =
            const { std::cell::RefCell::new(None) };
    }

    let registry = game.__horizon_mixins_horizon_suite_pack().assets.registry;
    let reg_ptr = registry as *const _ as usize;

    XRAY_TABLE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let rebuild = match guard.as_ref() {
            Some((ptr, vec)) => *ptr != reg_ptr || vec.len() != registry.len(),
            None => true,
        };
        if rebuild {
            let len = registry.len();
            let mut table = vec![0u16; len];
            for (idx, slot) in table.iter_mut().enumerate() {
                if let Some(st) = registry.state(horizon_world::registry::BlockStateId(idx as u32))
                {
                    *slot = mod_horizon_suite::xray_classify_block_bits(&st.name);
                }
            }
            *guard = Some((reg_ptr, table));
        }
        if let Some((_, table)) = guard.as_ref()
            && let Some(&block_bits) = table.get(state.0 as usize)
            && mod_horizon_suite::xray_should_hide_bits(block_bits, settings_bits)
        {
            *hidden = true;
        }
    });
}
