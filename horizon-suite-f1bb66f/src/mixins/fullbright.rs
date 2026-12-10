fn fullbright(game: &mut Game<'_>) {
    let settings_gamma = game.__horizon_mixins_horizon_suite_settings().gamma;
    let renderer_gamma = game
        .__horizon_mixins_horizon_suite_renderer()
        .as_ref()
        .map(|r| r.gamma);
    let cmd = mod_horizon_suite::take_gamma_command(settings_gamma, renderer_gamma);
    if let Some(renderer) = game.__horizon_mixins_horizon_suite_renderer().as_mut() {
        if let Some(gamma) = cmd.gamma
            && renderer.gamma != gamma
        {
            renderer.gamma = gamma;
        }
        if cmd.force_fullbright {
            renderer.fullbright = true;
        }
    }

    if mod_horizon_suite::take_elytra_scan_request() {
        use mod_horizon_suite::{
            ChunkObservation, ELYTRA_ITEM_ID, ScanBatch, TAG_BREWING_STAND, TAG_CITY_ACCENT,
            TAG_DRAGON_HEAD, TAG_NONE, TAG_PURPUR, elytra_chunk_stamps, elytra_classify_block,
            elytra_should_scan_dim, submit_elytra_scan,
        };

        let dim_id = game.__horizon_mixins_horizon_suite_dim().id();
        let auto_seed = game
            .__horizon_mixins_horizon_suite_remote()
            .is_none()
            .then_some(game.__horizon_mixins_horizon_suite_level().seed);

        if !elytra_should_scan_dim(dim_id) {
            submit_elytra_scan(ScanBatch {
                dimension: dim_id.to_owned(),
                auto_seed,
                elytra_frames: Vec::new(),
                chunks: Vec::new(),
            });
            return;
        }

        static TAG_TABLE: std::sync::Mutex<Option<(usize, Vec<u8>)>> = std::sync::Mutex::new(None);
        let registry = game.__horizon_mixins_horizon_suite_pack().assets.registry;
        let reg_ptr = registry as *const _ as usize;

        let Ok(mut table_guard) = TAG_TABLE.lock() else {
            return;
        };
        let rebuild = match table_guard.as_ref() {
            Some((ptr, vec)) => *ptr != reg_ptr || vec.len() != registry.len(),
            None => true,
        };
        if rebuild {
            let len = registry.len();
            let mut table = vec![TAG_NONE; len];
            for (idx, slot) in table.iter_mut().enumerate() {
                if let Some(st) = registry.state(horizon_world::registry::BlockStateId(idx as u32))
                {
                    *slot = elytra_classify_block(&st.name);
                }
            }
            *table_guard = Some((reg_ptr, table));
        }
        let tags = match table_guard.as_ref() {
            Some((_, vec)) => vec.as_slice(),
            None => return,
        };

        let tag_of = |state_id: u32| -> u8 { tags.get(state_id as usize).copied().unwrap_or(0) };

        // 1. Live Elytra item frames (exact Elytra coordinates).
        let mut elytra_frames = Vec::new();
        for frame in game.__horizon_mixins_horizon_suite_item_frames().iter() {
            if frame
                .item
                .as_ref()
                .is_some_and(|stack| stack.item.as_ref() == ELYTRA_ITEM_ID)
            {
                elytra_frames.push(frame.pos);
            }
        }

        // 2. Scan only newly loaded or modified chunks using palette fast-path.
        let cached = elytra_chunk_stamps();
        let mut chunks = Vec::new();
        let mut buf = [0u32; 4096];

        for (&(cx, cz), chunk) in &game.__horizon_mixins_horizon_suite_world().chunks {
            let stamp = std::sync::Arc::as_ptr(chunk) as usize;
            if cached.get(&(cx, cz)).copied() == Some(stamp) {
                continue;
            }

            let mut dragon_heads = Vec::new();
            let mut brewing_stands = Vec::new();
            let mut purpur_count: u32 = 0;
            let mut accent_count: u32 = 0;
            let mut purpur_min = [i32::MAX; 3];
            let mut purpur_max = [i32::MIN; 3];

            let min_y = chunk.min_y();
            let world_x0 = cx * 16;
            let world_z0 = cz * 16;

            for (sec_idx, section) in chunk.sections.iter().enumerate() {
                // Fast-path skip: inspect palette in O(palette_len) without unpacking 4096 blocks.
                if let Some(pal) = section.blocks.palette() {
                    if !pal.iter().any(|&sid| tag_of(sid) != TAG_NONE) {
                        continue;
                    }
                } else if !section.blocks.is_global() {
                    if tag_of(section.get(0)) == TAG_NONE {
                        continue;
                    }
                }

                section.unpack(&mut buf);
                let base_y = min_y + (sec_idx as i32) * 16;
                for (i, &state_id) in buf.iter().enumerate() {
                    let tag = tag_of(state_id);
                    if tag == TAG_NONE {
                        continue;
                    }
                    let wx = world_x0 + (i & 15) as i32;
                    let wz = world_z0 + ((i >> 4) & 15) as i32;
                    let wy = base_y + ((i >> 8) & 15) as i32;
                    match tag {
                        TAG_DRAGON_HEAD => dragon_heads.push([wx, wy, wz]),
                        TAG_BREWING_STAND => brewing_stands.push([wx, wy, wz]),
                        TAG_PURPUR => {
                            purpur_count += 1;
                            if wx < purpur_min[0] {
                                purpur_min[0] = wx;
                            }
                            if wy < purpur_min[1] {
                                purpur_min[1] = wy;
                            }
                            if wz < purpur_min[2] {
                                purpur_min[2] = wz;
                            }
                            if wx > purpur_max[0] {
                                purpur_max[0] = wx;
                            }
                            if wy > purpur_max[1] {
                                purpur_max[1] = wy;
                            }
                            if wz > purpur_max[2] {
                                purpur_max[2] = wz;
                            }
                        }
                        TAG_CITY_ACCENT => {
                            accent_count += 1;
                        }
                        _ => {}
                    }
                }
            }

            if purpur_count == 0 {
                purpur_min = [world_x0, min_y, world_z0];
                purpur_max = [world_x0, min_y, world_z0];
            }

            chunks.push(ChunkObservation {
                chunk: (cx, cz),
                stamp,
                dragon_heads,
                brewing_stands,
                purpur_count,
                accent_count,
                purpur_min,
                purpur_max,
            });
        }

        submit_elytra_scan(ScanBatch {
            dimension: dim_id.to_owned(),
            auto_seed,
            elytra_frames,
            chunks,
        });
    }
}
