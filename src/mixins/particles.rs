fn particles(game: &mut Game<'_>) {
    // The integrated server's thread ticks particles too: it has no camera, and must not
    // take the window's sparkles.
    if game.is_logical_server() {
        return;
    }
    ::mod_visuality::bridge::particle_setting(game.settings.particles == 2);
    for (at, lifetime, size) in ::mod_visuality::bridge::take_sparkles() {
        crate::game::render_tick::visuality_sparkle::spawn(game, at, lifetime, size);
    }
}
