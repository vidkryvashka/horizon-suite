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
}
