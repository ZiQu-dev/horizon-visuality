//! The mod's particle types and what moves them. `ModParticle::velocity` arrives as the
//! spawn call passed it, `[seed, floor height, 0]`: the only way to hand a provider anything
//! about the world.
use crate::motion::{
    Blob, Body, Falling, Rng, blob_tick, blob_velocity, fade, fall_tick, feather_turn,
    frame_by_age, soul_tick, soul_velocity,
};
use mod_api::{ModParticle, ParticleProvider, ParticleProviders};
use std::sync::Arc;

pub const FALLING: [(&str, Falling); 6] = [
    ("visuality:bone", Falling::Solid),
    ("visuality:wither_bone", Falling::Solid),
    ("visuality:emerald", Falling::Solid),
    ("visuality:feather", Falling::Feather),
    ("visuality:cold_feather", Falling::Feather),
    ("visuality:warm_feather", Falling::Feather),
];
pub const SOUL: &str = "visuality:soul";
pub const CHARGE: &str = "visuality:charge";
pub const BLOB: &str = "visuality:slime_blob";
pub const SMALL_BLOB: &str = "visuality:small_slime_blob";
const SOUL_FRAMES: u32 = 11;
const CHARGE_FRAMES: u32 = 7;

/// `state`: floor height, seed, the tick it came to rest (0 in the air), first turn.
struct FallingProvider(Falling);

impl ParticleProvider for FallingProvider {
    fn tick(&self, particle: &mut ModParticle) {
        if particle.age == 1 {
            particle.state = [particle.velocity[1], particle.velocity[0], 0.0, 0.0];
            particle.velocity = [0.0, -0.25, 0.0];
            let mut rng = Rng::new(particle.state[1] as u64);
            particle.lifetime = (8.0 / (rng.float() * 0.8 + 0.2)) as i32 + 12;
            particle.size = self.0.size(&mut rng);
            particle.state[3] = f64::from(rng.int(self.0.turns()));
            particle.frame = particle.state[3] as u32;
        }
        particle.rgba[3] = fade(particle.age - 1, particle.lifetime);
        let seed = (particle.state[1] as u64).wrapping_add(particle.age as u64);
        let body = fall_tick(
            Body {
                position: particle.position,
                velocity: particle.velocity,
                grounded: particle.state[2] != 0.0,
            },
            self.0,
            particle.age,
            particle.state[0],
            &mut Rng::new(seed),
        );
        particle.position = body.position;
        particle.velocity = body.velocity;
        if !body.grounded {
            if self.0 == Falling::Feather {
                let clockwise = particle.state[1] as u64 % 2 == 0;
                particle.frame = feather_turn(particle.state[3] as i32, clockwise, particle.age);
            }
        } else if particle.state[2] == 0.0 {
            particle.state[2] = f64::from(particle.age);
        }
    }
}

struct SoulProvider;

impl ParticleProvider for SoulProvider {
    fn tick(&self, particle: &mut ModParticle) {
        if particle.age == 1 {
            let mut rng = Rng::new(particle.velocity[0] as u64);
            particle.velocity = soul_velocity(&mut rng);
            particle.lifetime = 16 + rng.int(5);
            let scale = 3.0 + rng.float() as f32;
            particle.size = rng.quad_size(scale);
        }
        let body = soul_tick(Body {
            position: particle.position,
            velocity: particle.velocity,
            grounded: false,
        });
        particle.position = body.position;
        particle.velocity = body.velocity;
        particle.frame = frame_by_age(particle.age, particle.lifetime, SOUL_FRAMES);
    }
}

/// `state`: floor height, how it moves (0 falling, 1 resting, 2 rising). The number is how
/// many sprites it picks from.
struct BlobProvider(i32);

impl ParticleProvider for BlobProvider {
    fn tick(&self, particle: &mut ModParticle) {
        if particle.age == 1 {
            let [seed, floor, scale] = particle.velocity;
            let mut rng = Rng::new(seed as u64);
            particle.state = [floor, 0.0, 0.0, 0.0];
            particle.velocity = blob_velocity(&mut rng);
            particle.lifetime = 10 + rng.int(7);
            let scale = scale as f32 + rng.int(6) as f32 / 10.0;
            particle.size = rng.quad_size(scale);
            particle.frame = rng.int(self.0) as u32;
            particle.rgba[3] = 0.8;
        }
        // The original's fade starts from 1 at half its life, not from 0.8.
        if particle.age - 1 > particle.lifetime / 2 {
            particle.rgba[3] = fade(particle.age - 1, particle.lifetime);
        }
        let blob = match particle.state[1] as i32 {
            1 => Blob::Resting,
            2 => Blob::Rising,
            _ => Blob::Falling,
        };
        let body = Body {
            position: particle.position,
            velocity: particle.velocity,
            grounded: false,
        };
        let (body, blob) = blob_tick(body, blob, particle.state[0]);
        particle.position = body.position;
        particle.velocity = body.velocity;
        particle.state[1] = f64::from(blob as i32);
    }
}

struct ChargeProvider;

impl ParticleProvider for ChargeProvider {
    fn tick(&self, particle: &mut ModParticle) {
        if particle.age == 1 {
            let mut rng = Rng::new(particle.velocity[0] as u64);
            particle.velocity = [0.0; 3];
            particle.lifetime = 8 + rng.int(4);
            particle.size = rng.quad_size(1.25);
        }
        particle.frame = frame_by_age(particle.age, particle.lifetime, CHARGE_FRAMES);
    }
}

pub fn register(providers: &mut dyn ParticleProviders) {
    for (name, kind) in FALLING {
        providers.register(name.into(), Arc::new(FallingProvider(kind)));
    }
    providers.register(SOUL.into(), Arc::new(SoulProvider));
    providers.register(CHARGE.into(), Arc::new(ChargeProvider));
    providers.register(BLOB.into(), Arc::new(BlobProvider(3)));
    providers.register(SMALL_BLOB.into(), Arc::new(BlobProvider(2)));
}
