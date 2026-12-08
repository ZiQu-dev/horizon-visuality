# Visuality for Horizon

A native-mod port of [Visuality](https://github.com/PinkGoosik/visuality) by PinkGoosik (MIT),
for Minecraft 26.3. Client-side only: the server needs nothing. Credits: `NOTICE.md`.

## Build requirement

Pinned to Horizon Nightly 2026-12-06 (`11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`), which has a signed
Mod SDK, and horizon-mixins `e59da90`. `cargo horizon-mod build` and the launcher build it from the
registry package as they are. Each new Nightly needs a rebuild.

## Effects

| Effect | Where it lives |
|---|---|
| Sparkles on gold, diamond and emerald ores and amethyst clusters (full-bright) | `effects.rs`, `game/sparkle.rs` |
| Soul wisps on soul sand and soul soil, idle and while sprinting | `effects.rs`, `mixins/sprint.rs` |
| Sparks on charged creepers | `effects.rs`, `mixins/synced_data.rs` |
| Sparkles on shiny armor: mobs, players, yourself outside first person | `effects.rs`, `mixins/particles.rs` |
| Bones, wither bones, emeralds and three kinds of feather on your hits | `effects.rs`, `particles.rs` |
| Rain circles on water, in the biome's water colour | `effects.rs`, `shaders/pipeline/water_circle.wgsl` |

The original's slime blobs are switched off in its own source, so they aren't ported.

## Settings

Switches and the water circles' density and radius: Options > Mods > Visuality > Config.
The three lists (hit particles, shiny armor, shiny blocks) are a text file the mod writes on
first start: `horizon-mod-data/visuality/lists.txt` in the game folder. Rejoin the world after
editing it.

## Mixins

The mod API doesn't show these on a client, so the mod reads engine internals. Check them on
every pin change.

| Target | Why |
|---|---|
| `remote_mob_data` (HEAD) | A creeper's charge and a chicken's variant |
| `sprint_dust`, three `runners.push` calls (MODIFY_ARG) | Who sprints. `sprint_particle` takes a closure, which can't be hooked |
| `tick_particle_spawns` (HEAD) | Full-bright sparkles, others' armor (a client `LivingEntity` is only its own player), the Particles setting |

The client runs `tick_particle_spawns`. `tick_particles` is the server thread's path.

## Differences from the original

- Falling particles turn in eight fixed steps. They stop at a floor height found when they
  spawn and don't collide with anything else. Soul wisps don't collide.
- Display ticks are the mod's own 1,334 samples a tick, with its own random stream.
- The rabbit's hop crumb makes no soul wisp.
- Whether rain falls is judged by the biome's temperature, ignoring height.
- Water circles are unlit pipeline quads. They are shaded by the light where they appear, an
  approximation of vanilla's lightmap.
- Under a `shaders/` pack with its own terrain programs (Horizon's `terrain-test` fixture) the
  water circles don't show, at any render stage tried. The other effects do. They show under
  `post-test`, a pack without terrain programs, and the native `golden_hour`.
- In a window, the first click after the window gets focus is swallowed by the game itself.

## Checked

0.1.2 changes only the icon and the version; everything below was run on 0.1.1's code, which is the same.

2026-12-08, on Nightly `11cd443` built by the launcher from the registry package's sources, on a
private `Xvfb`. Counts come from the engine's counter of particles made; sparkles aren't in it,
so they were counted as near-white pixels over ten night frames against the same view without
them.

- `rustc --test` on `src/motion.rs` (4 tests) and `src/config.rs` (1 test).
- Hits: 4 particles with a diamond sword (skeleton, wither skeleton, chicken, villager), 1 to 3
  bare-handed, 0 for a cow. Sprinting on soul sand: 51 wisps from 201 sprint particles.
- Ore sparkles (+2,927 pixels), amethyst (+4,912), armor on zombies, charged against ordinary
  creeper (9 particles against none), water circles by day and at night.
- Every switch off and on: sparkles and shiny blocks apart from each other, armor, souls,
  charge, hits, water circles, colour.
- Tag and id entries in `lists.txt` (`#minecraft:chest_armor`), picked up and dropped with F3+T;
  hits still work after both reloads.
- Windowed: real mouse clicks, resizing to 900x600, Polish setting names.
- Shader packs `post-test`, `terrain-test` and `golden_hour`: see the limit above.
- As a guest of a host **without the mod**, over TCP (a LAN world): the host's armor (+442, +875
  and +614 pixels in three rounds, 0 without it), its sprinting on soul sand (42 wisps from
  205), a creeper the server charged (0, then 8), hits, and disconnecting and rejoining.

Not checked: a vanilla Java server, a dedicated server, other platforms than Linux, Vulkan on
other drivers than RADV. Mod tick time was measured on an older build only: 0.08 to 0.11 ms on
average, without particle drawing.

## Building and testing

Run `cargo horizon-mod build` in this folder, or add the mod in the launcher. In `horizon-ctl` test scripts don't pause with `hold q`: Q drops the held item.
