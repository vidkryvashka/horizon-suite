fn fullbright(game: &mut Game<'_>) {
    let (fullbright_held, settings_gamma) = {
        let s = game.__horizon_mixins_xray_settings();
        (s.fullbright_held, s.gamma)
    };
    let renderer_gamma = game
        .__horizon_mixins_xray_renderer()
        .as_ref()
        .map(|r| r.gamma);
    if let Some(gamma) = mod_xray::take_gamma_target(fullbright_held, settings_gamma, renderer_gamma)
        && let Some(renderer) = game.__horizon_mixins_xray_renderer().as_mut()
        && renderer.gamma != gamma
    {
        renderer.gamma = gamma;
    }
}
