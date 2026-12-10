fn boatfly(game: &Game<'_>, boat: &mut Boat, controlled: bool) {
    if !controlled {
        return;
    }
    let camera_yaw = *game.__horizon_mixins_horizon_suite_yaw();
    if let Some(step) = mod_horizon_suite::step_boat_fly(camera_yaw, boat.yaw, boat.on_ground) {
        boat.velocity = Vec3::new(step.vel[0], step.vel[1], step.vel[2]);
        if let Some(yaw) = step.yaw {
            boat.yaw = yaw;
        }
        if step.zero_delta_rotation {
            boat.delta_rotation = 0.0;
        }
        if step.reset_fall {
            boat.fall_distance = 0.0;
        }
        boat.out_of_control = 0.0;
    }
}
