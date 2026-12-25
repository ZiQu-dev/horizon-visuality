fn slime(game: &Game<'_>, events: &mut Vec<::horizon_client::mobs::MobEvent>) {
    // The integrated server's thread handles its mobs' events too, and draws nothing.
    if game.is_logical_server() || !::mod_visuality::bridge::slime_blobs() {
        return;
    }
    // Only a landing slime makes these one by one, around its feet: the nearest one did.
    events.retain(|event| {
        let ::horizon_client::mobs::MobEvent::Particles {
            kind: "item_slime",
            at,
            count: 0,
        } = event
        else {
            return true;
        };
        let away = |m: &::horizon_client::mobs::Mob| {
            (m.position.x - at[0]).powi(2)
                + (m.position.y - at[1]).powi(2)
                + (m.position.z - at[2]).powi(2)
        };
        let slime = game
            .mobs
            .iter()
            .filter(|m| m.species() == ::horizon_client::mobs::Species::Slime && !m.removed)
            .min_by(|a, b| away(a).total_cmp(&away(b)));
        let Some(slime) = slime else {
            return true;
        };
        ::mod_visuality::bridge::slime_blob(slime.extra.size as i32, *at);
        false
    });
}
