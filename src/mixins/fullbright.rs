fn fullbright(game: &mut Game<'_>) {
    let settings = game.__horizon_mixins_souvenir_settings();
    let settings_gamma = settings.gamma;
    let camera_far = ((settings.render_distance.max(2) as f32) * 64.0)
        .max((settings.cloud_range.max(2) as f32) * 16.0);
    mod_souvenir::set_camera_far(camera_far);

    // Keep Souvenir's active dimension synced (zero-lock except when changing dimensions).
    {
        thread_local! {
            static LAST_DIM: std::cell::RefCell<String> =
                const { std::cell::RefCell::new(String::new()) };
        }
        let dim_id = game.__horizon_mixins_souvenir_dim().id();
        LAST_DIM.with(|cell| {
            let mut last = cell.borrow_mut();
            if last.as_str() != dim_id {
                last.clear();
                last.push_str(dim_id);
                mod_souvenir::set_current_dimension(dim_id);
            }
        });
    }

    let renderer_gamma = game
        .__horizon_mixins_souvenir_renderer()
        .as_ref()
        .map(|r| r.gamma);
    let cmd = mod_souvenir::take_gamma_command(settings_gamma, renderer_gamma);
    if let Some(renderer) = game.__horizon_mixins_souvenir_renderer().as_mut() {
        if let Some(gamma) = cmd.gamma
            && renderer.gamma != gamma
        {
            renderer.gamma = gamma;
        }
        if cmd.force_fullbright {
            renderer.fullbright = true;
        }
    }

    // Sync live user-bound keybinds from Horizon settings whenever requested.
    if mod_souvenir::take_keybind_sync_request() {
        let mods = &game.__horizon_mixins_souvenir_settings().mods;
        let mut updates = Vec::with_capacity(mod_souvenir::KEYBIND_DEFAULTS.len());
        for &(id, default_key) in &mod_souvenir::KEYBIND_DEFAULTS {
            let (bound_key, modifiers) = mods.binding("souvenir", id, (default_key, 0));
            updates.push((id, bound_key, modifiers));
        }
        mod_souvenir::submit_keybinds(updates);
    }

    // Probe singleplayer integrated-server world seed once per world session (non-blocking).
    if mod_souvenir::take_auto_seed_probe() {
        if let Some(integrated) = game.__horizon_mixins_souvenir_integrated().as_ref() {
            let _ = integrated.post(|srv| {
                let seed = srv.__horizon_mixins_souvenir_level().seed;
                mod_souvenir::set_elytra_auto_seed(seed);
            });
        } else if game.__horizon_mixins_souvenir_remote().is_none() {
            mod_souvenir::set_elytra_auto_seed(
                game.__horizon_mixins_souvenir_level().seed,
            );
        }
    }

    // Update cached valid hotbar block slot for Scaffold auto-switch (works in SP + MP).
    if mod_souvenir::scaffold_active() {
        static SCAFFOLD_BLOCKS: std::sync::Mutex<Option<(usize, std::collections::HashSet<String>)>> =
            std::sync::Mutex::new(None);
        let registry = game.__horizon_mixins_souvenir_pack().assets.registry;
        let reg_ptr = registry as *const _ as usize;
        if let Ok(mut guard) = SCAFFOLD_BLOCKS.lock() {
            let rebuild = match guard.as_ref() {
                Some((ptr, _)) => *ptr != reg_ptr,
                None => true,
            };
            if rebuild {
                let mut set = std::collections::HashSet::new();
                for idx in 0..registry.len() {
                    if let Some(st) =
                        registry.state(horizon_world::registry::BlockStateId(idx as u32))
                        && mod_souvenir::scaffold_is_valid_block(&st.name)
                    {
                        set.insert(st.name.clone());
                    }
                }
                *guard = Some((reg_ptr, set));
            }
            if let Some((_, valid)) = guard.as_ref() {
                let mut found: Option<u8> = None;
                for (idx, slot) in game
                    .__horizon_mixins_souvenir_inventory()
                    .iter()
                    .take(9)
                    .enumerate()
                {
                    if let Some(stack) = slot
                        && stack.count > 0
                        && valid.contains(stack.item.as_ref())
                    {
                        found = Some(idx as u8);
                        break;
                    }
                }
                mod_souvenir::set_scaffold_hotbar_slot(found);
            }
        }
    }

    let do_elytra = mod_souvenir::take_elytra_scan_request();
    let do_newchunks = mod_souvenir::take_newchunks_scan_request();
    let do_block_esp = mod_souvenir::take_block_esp_scan_request();

    if do_elytra {
        use mod_souvenir::{
            ChunkObservation, ELYTRA_ITEM_ID, ScanBatch, TAG_BREWING_STAND, TAG_CITY_ACCENT,
            TAG_DRAGON_HEAD, TAG_NONE, TAG_PURPUR, elytra_chunk_stamps, elytra_classify_block,
            elytra_should_scan_dim, submit_elytra_scan,
        };

        let dim_id = game.__horizon_mixins_souvenir_dim().id();
        let auto_seed = if game.__horizon_mixins_souvenir_remote().is_none() {
            Some(game.__horizon_mixins_souvenir_level().seed)
        } else {
            None
        };

        if !elytra_should_scan_dim(dim_id) {
            submit_elytra_scan(ScanBatch {
                dimension: dim_id.to_owned(),
                auto_seed,
                elytra_frames: Vec::new(),
                chunks: Vec::new(),
            });
        } else {
            static TAG_TABLE: std::sync::Mutex<Option<(usize, Vec<u8>)>> =
                std::sync::Mutex::new(None);
            let registry = game.__horizon_mixins_souvenir_pack().assets.registry;
            let reg_ptr = registry as *const _ as usize;

            if let Ok(mut table_guard) = TAG_TABLE.lock() {
                let rebuild = match table_guard.as_ref() {
                    Some((ptr, vec)) => *ptr != reg_ptr || vec.len() != registry.len(),
                    None => true,
                };
                if rebuild {
                    let len = registry.len();
                    let mut table = vec![TAG_NONE; len];
                    for (idx, slot) in table.iter_mut().enumerate() {
                        if let Some(st) =
                            registry.state(horizon_world::registry::BlockStateId(idx as u32))
                        {
                            *slot = elytra_classify_block(&st.name);
                        }
                    }
                    *table_guard = Some((reg_ptr, table));
                }
                if let Some((_, tags)) = table_guard.as_ref() {
                    let tag_of =
                        |state_id: u32| -> u8 { tags.get(state_id as usize).copied().unwrap_or(0) };

                    let mut elytra_frames = Vec::new();
                    for frame in game.__horizon_mixins_souvenir_item_frames().iter() {
                        if frame
                            .item
                            .as_ref()
                            .is_some_and(|stack| stack.item.as_ref() == ELYTRA_ITEM_ID)
                        {
                            elytra_frames.push(frame.pos);
                        }
                    }

                    let cached = elytra_chunk_stamps();
                    let mut chunks = Vec::new();
                    let mut buf = [0u32; 4096];

                    for (&(cx, cz), chunk) in &game.__horizon_mixins_souvenir_world().chunks {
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
        }
    }

    if do_newchunks {
        use mod_souvenir::{
            NewChunksBatch, newchunks_is_flowing_fluid, newchunks_seen_snapshot,
            submit_newchunks_scan,
        };

        static NC_FLUID_TABLE: std::sync::Mutex<Option<(usize, Vec<bool>)>> =
            std::sync::Mutex::new(None);
        let dim_id = game.__horizon_mixins_souvenir_dim().id();
        let registry = game.__horizon_mixins_souvenir_pack().assets.registry;
        let reg_ptr = registry as *const _ as usize;

        if let Ok(mut guard) = NC_FLUID_TABLE.lock() {
            let rebuild = match guard.as_ref() {
                Some((ptr, vec)) => *ptr != reg_ptr || vec.len() != registry.len(),
                None => true,
            };
            if rebuild {
                let len = registry.len();
                let mut table = vec![false; len];
                for (idx, slot) in table.iter_mut().enumerate() {
                    if let Some(st) =
                        registry.state(horizon_world::registry::BlockStateId(idx as u32))
                    {
                        let level = st.properties.get("level").map(|s| s.as_str());
                        *slot = newchunks_is_flowing_fluid(&st.name, level);
                    }
                }
                *guard = Some((reg_ptr, table));
            }
            if let Some((_, table)) = guard.as_ref() {
                let is_flowing =
                    |sid: u32| -> bool { table.get(sid as usize).copied().unwrap_or(false) };
                let seen = newchunks_seen_snapshot();
                let mut initial_chunks = Vec::new();
                let mut buf = [0u32; 4096];

                for (&(cx, cz), chunk) in &game.__horizon_mixins_souvenir_world().chunks {
                    if seen.contains(&(cx, cz)) {
                        continue;
                    }
                    let mut has_flowing = false;
                    for section in &chunk.sections {
                        if let Some(pal) = section.blocks.palette() {
                            if pal.iter().any(|&sid| is_flowing(sid)) {
                                has_flowing = true;
                                break;
                            }
                        } else if !section.blocks.is_global() {
                            if is_flowing(section.get(0)) {
                                has_flowing = true;
                                break;
                            }
                        } else {
                            section.unpack(&mut buf);
                            if buf.iter().any(|&sid| is_flowing(sid)) {
                                has_flowing = true;
                                break;
                            }
                        }
                    }
                    initial_chunks.push((cx, cz, has_flowing));
                }

                submit_newchunks_scan(NewChunksBatch {
                    dimension: dim_id.to_owned(),
                    initial_chunks,
                });
            }
        }
    }

    if do_block_esp {
        use mod_souvenir::{
            BLOCK_ESP_TAG_NONE, BlockEspBatch, ChunkBlockEspScan, block_esp_chunk_stamps,
            block_esp_classify_block, submit_block_esp_scan,
        };

        static BLOCK_ESP_TABLE: std::sync::Mutex<Option<(usize, Vec<u8>)>> =
            std::sync::Mutex::new(None);
        let dim_id = game.__horizon_mixins_souvenir_dim().id();
        let registry = game.__horizon_mixins_souvenir_pack().assets.registry;
        let reg_ptr = registry as *const _ as usize;

        if let Ok(mut guard) = BLOCK_ESP_TABLE.lock() {
            let rebuild = match guard.as_ref() {
                Some((ptr, vec)) => *ptr != reg_ptr || vec.len() != registry.len(),
                None => true,
            };
            if rebuild {
                let len = registry.len();
                let mut table = vec![BLOCK_ESP_TAG_NONE; len];
                for (idx, slot) in table.iter_mut().enumerate() {
                    if let Some(st) =
                        registry.state(horizon_world::registry::BlockStateId(idx as u32))
                    {
                        *slot = block_esp_classify_block(&st.name);
                    }
                }
                *guard = Some((reg_ptr, table));
            }
            if let Some((_, tags)) = guard.as_ref() {
                let tag_of = |sid: u32| -> u8 {
                    tags.get(sid as usize).copied().unwrap_or(BLOCK_ESP_TAG_NONE)
                };
                let cached = block_esp_chunk_stamps();
                let world_chunks = &game.__horizon_mixins_souvenir_world().chunks;
                let mut loaded_chunks = Vec::with_capacity(world_chunks.len());
                let mut scanned_chunks = Vec::new();
                let mut buf = [0u32; 4096];

                for (&(cx, cz), chunk) in world_chunks {
                    loaded_chunks.push((cx, cz));
                    let stamp = std::sync::Arc::as_ptr(chunk) as usize;
                    if cached.get(&(cx, cz)).copied() == Some(stamp) {
                        continue;
                    }

                    let mut blocks = Vec::new();
                    let min_y = chunk.min_y();
                    let world_x0 = cx * 16;
                    let world_z0 = cz * 16;

                    for (sec_idx, section) in chunk.sections.iter().enumerate() {
                        if let Some(pal) = section.blocks.palette() {
                            if !pal.iter().any(|&sid| tag_of(sid) != BLOCK_ESP_TAG_NONE) {
                                continue;
                            }
                        } else if !section.blocks.is_global()
                            && tag_of(section.get(0)) == BLOCK_ESP_TAG_NONE
                        {
                            continue;
                        }

                        section.unpack(&mut buf);
                        let base_y = min_y + (sec_idx as i32) * 16;
                        for (i, &state_id) in buf.iter().enumerate() {
                            let tag = tag_of(state_id);
                            if tag == BLOCK_ESP_TAG_NONE {
                                continue;
                            }
                            let wx = world_x0 + (i & 15) as i32;
                            let wz = world_z0 + ((i >> 4) & 15) as i32;
                            let wy = base_y + ((i >> 8) & 15) as i32;
                            blocks.push(([wx, wy, wz], tag));
                        }
                    }

                    scanned_chunks.push(ChunkBlockEspScan {
                        chunk: (cx, cz),
                        stamp,
                        blocks,
                    });
                }

                submit_block_esp_scan(BlockEspBatch {
                    dimension: dim_id.to_owned(),
                    loaded_chunks,
                    scanned_chunks,
                });
            }
        }
    }
}
