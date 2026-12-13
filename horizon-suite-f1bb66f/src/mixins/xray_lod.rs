fn xray_lod() -> ::core::ops::ControlFlow<(u32, bool)> {
    if mod_horizon_suite::xray_active() {
        ::core::ops::ControlFlow::Break((0, false))
    } else {
        ::core::ops::ControlFlow::Continue(())
    }
}
