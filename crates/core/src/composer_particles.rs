//! The particles the composer throws from the caret while you type: which
//! effect plays, saved as `composerParticles` in the app's `settings.json`,
//! and the motion each effect follows.

use serde_json::Value;

/// The `composerParticles` key of the app's settings file.
pub const KEY: &str = "composerParticles";
/// How long a kiss's flight lasts, in seconds.
pub const KISS_LIFE: f32 = 0.9;
/// How long a spark burst lasts, in seconds.
pub const SPARKS_LIFE: f32 = 0.75;
/// How long a lightning bolt lasts, in seconds.
pub const LIGHTNING_LIFE: f32 = 0.34;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ComposerParticles {
    /// Embers jumping from the caret, cooling as they fall.
    #[default]
    Sparks,
    /// Blue bolts cracking out of the caret.
    Lightning,
    /// Kisses and hearts floating up from the caret.
    Kisses,
    /// Nothing plays.
    Off,
}

impl ComposerParticles {
    pub const ALL: [ComposerParticles; 4] = [
        ComposerParticles::Sparks,
        ComposerParticles::Lightning,
        ComposerParticles::Kisses,
        ComposerParticles::Off,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ComposerParticles::Sparks => "Sparks",
            ComposerParticles::Lightning => "Lightning",
            ComposerParticles::Kisses => "Kisses",
            ComposerParticles::Off => "Off",
        }
    }

    /// One line for Configuration, next to the choice: what it does.
    pub fn summary(self) -> &'static str {
        match self {
            ComposerParticles::Sparks => {
                "Sparks jump from the caret as you type, unless the system reduces motion."
            }
            ComposerParticles::Lightning => {
                "Lightning bolts crackle from the caret as you type, unless the system reduces motion."
            }
            ComposerParticles::Kisses => {
                "Kisses float up as you type, unless the system reduces motion."
            }
            ComposerParticles::Off => "Nothing plays while typing.",
        }
    }

    /// The saved value. `"off"` is Off and the other names are themselves;
    /// the old `"auto"` and anything unknown mean the default effect, so
    /// existing settings keep playing.
    pub fn from_json(value: Option<&Value>) -> Self {
        match value
            .and_then(Value::as_str)
            .map(|text| text.to_ascii_lowercase())
            .as_deref()
        {
            Some("lightning") => ComposerParticles::Lightning,
            Some("kisses") => ComposerParticles::Kisses,
            Some("off") => ComposerParticles::Off,
            _ => ComposerParticles::Sparks,
        }
    }

    pub fn to_json(self) -> Value {
        Value::String(self.label().to_ascii_lowercase())
    }

    /// Whether a particle flies, given the system's reduce-motion setting.
    pub fn plays(self, reduce_motion: bool) -> bool {
        self != ComposerParticles::Off && !reduce_motion
    }

    /// How long one particle of this effect lives, in seconds.
    pub fn life(self) -> f32 {
        match self {
            ComposerParticles::Sparks => SPARKS_LIFE,
            ComposerParticles::Lightning => LIGHTNING_LIFE,
            ComposerParticles::Kisses => KISS_LIFE,
            ComposerParticles::Off => 0.,
        }
    }
}

/// A stable pseudo-random value in 0..1 for particle `i`'s `salt`.
pub fn noise(i: usize, salt: u32) -> f32 {
    let mut x = (i as u32).wrapping_mul(0x9E37_79B9) ^ salt.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x & 0xFFFF) as f32 / 65535.
}

/// Gravity pulling embers back down, in px per second squared.
const SPARKS_GRAVITY: f32 = 420.;
/// How far back along its path an ember's trail reaches, in seconds.
const EMBER_TRAIL: f32 = 0.024;
/// How many dots make up an ember's trail.
const TRAIL_STEPS: usize = 3;

/// One dot of an ember or of its trail, relative to the caret (`dy` negative
/// is up): its size, how bright it is left, and how hot (`1` just left the
/// caret, `0` cooled).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ember {
    pub dx: f32,
    pub dy: f32,
    pub dot: f32,
    pub alpha: f32,
    pub heat: f32,
}

/// The ember dots of burst `seed`, `age` (0..1 of [`SPARKS_LIFE`]) in: `count`
/// embers, each a short trail behind its head.
pub fn spark_embers(seed: usize, count: usize, age: f32) -> Vec<Ember> {
    let life = age.clamp(0., 1.);
    if life >= 1. {
        return Vec::new();
    }
    let t = life * SPARKS_LIFE;
    // They hold bright most of the flight and fade at the end.
    let fade = if life > 0.6 { (1. - life) / 0.4 } else { 1. };
    let mut out = Vec::with_capacity(count * TRAIL_STEPS);
    for k in 0..count {
        let s = seed * 17 + k * 5;
        // Upward, spread a little either side of straight up.
        let angle = -std::f32::consts::FRAC_PI_2 + (noise(s, 1) * 2. - 1.) * 1.1;
        let speed = 80. + 150. * noise(s, 2);
        let (vx, vy) = (angle.cos() * speed, angle.sin() * speed);
        let size = 0.8 + 1.5 * noise(s, 3);
        for step in 0..TRAIL_STEPS {
            let back = step as f32 * EMBER_TRAIL;
            if t < back {
                continue;
            }
            let at = t - back;
            let heat = 1. - (at / SPARKS_LIFE).clamp(0., 1.);
            let alpha = fade * (1. - step as f32 / TRAIL_STEPS as f32) * (0.4 + 0.6 * heat);
            out.push(Ember {
                dx: vx * at,
                dy: vy * at + 0.5 * SPARKS_GRAVITY * at * at,
                dot: size * (0.55 + 0.45 * heat),
                alpha: alpha.clamp(0., 1.),
                heat,
            });
        }
    }
    out
}

/// The flare that pops at the caret as a burst leaves: its sprite dot size
/// and its alpha, while it lasts (about a fifth of a second).
pub fn spark_flare(seed: usize, age: f32) -> Option<(f32, f32)> {
    let t = age.clamp(0., 1.) * SPARKS_LIFE;
    let life = 0.14 + 0.09 * noise(seed, 7);
    if t >= life {
        return None;
    }
    let p = t / life;
    let pop = 1. - (1. - p).powi(3);
    let dot = (0.5 + 0.6 * noise(seed, 9)) * (0.45 + 0.55 * pop);
    Some((dot, (1. - p).powf(1.2)))
}

/// How much of a bolt is drawn `age` (0..1) in: it shoots out fast, then holds.
pub fn bolt_reveal(age: f32) -> f32 {
    (age.clamp(0., 1.) / 0.35).min(1.)
}

/// A bolt's brightness at `age` (0..1): it flickers, then fades out.
pub fn bolt_alpha(seed: usize, age: f32) -> f32 {
    let life = age.clamp(0., 1.);
    if life >= 1. {
        return 0.;
    }
    let fade = if life > 0.45 { (1. - life) / 0.55 } else { 1. };
    let flicker = 0.55 + 0.45 * noise(seed * 37 + (life * 30.) as usize, 17);
    (fade * flicker).clamp(0., 1.)
}

/// The strokes of bolt `seed`: a compact main bolt (a few dozen px) and one
/// branch leaving its middle, as points relative to the caret (`y` negative
/// is up).
pub fn bolt_strokes(seed: usize) -> Vec<Vec<(f32, f32)>> {
    let base = -std::f32::consts::FRAC_PI_2 + (noise(seed, 11) * 2. - 1.) * 0.55;
    let mut main = vec![(0., 0.)];
    let mut at = (0f32, 0f32);
    for step in 0..5 {
        let s = seed * 23 + step;
        // Each joint kinks off the base heading, so the bolt zigzags as it climbs.
        let angle = base + (noise(s, 12) * 2. - 1.) * 0.85;
        let len = 5. + 5. * noise(s, 13);
        at.0 += angle.cos() * len;
        at.1 += angle.sin() * len;
        main.push(at);
    }
    // A branch leaves the middle joint out to one side.
    let side = if noise(seed, 14) > 0.5 { 1. } else { -1. };
    let mut branch = vec![main[3]];
    let mut from = main[3];
    for step in 0..3 {
        let s = seed * 31 + step;
        let angle = base + side * (0.7 + 0.5 * noise(s, 15));
        let len = 3. + 3. * noise(s, 16);
        from.0 += angle.cos() * len;
        from.1 += angle.sin() * len;
        branch.push(from);
    }
    vec![main, branch]
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn sparks_is_the_default_and_values_round_trip() {
        assert_eq!(
            ComposerParticles::from_json(None),
            ComposerParticles::Sparks
        );
        // Legacy "Auto" meant "on"; it now means the default effect.
        assert_eq!(
            ComposerParticles::from_json(Some(&json!("auto"))),
            ComposerParticles::Sparks
        );
        assert_eq!(
            ComposerParticles::from_json(Some(&json!("OFF"))),
            ComposerParticles::Off
        );
        // Unknown or mistyped values keep the default rather than silencing.
        assert_eq!(
            ComposerParticles::from_json(Some(&json!(false))),
            ComposerParticles::Sparks
        );
        assert_eq!(
            ComposerParticles::from_json(Some(&json!("none"))),
            ComposerParticles::Sparks
        );
        for choice in ComposerParticles::ALL {
            assert_eq!(
                ComposerParticles::from_json(Some(&choice.to_json())),
                choice
            );
        }
    }

    #[test]
    fn each_effect_has_its_own_name() {
        let names: Vec<&str> = ComposerParticles::ALL.iter().map(|c| c.label()).collect();
        assert_eq!(names, ["Sparks", "Lightning", "Kisses", "Off"]);
    }

    #[test]
    fn reduce_motion_silences_every_effect_and_off_never_plays() {
        for choice in ComposerParticles::ALL {
            assert!(!choice.plays(true));
        }
        assert!(!ComposerParticles::Off.plays(false));
        assert!(ComposerParticles::Sparks.plays(false));
        assert!(ComposerParticles::Lightning.plays(false));
        assert!(ComposerParticles::Kisses.plays(false));
    }

    #[test]
    fn a_spark_burst_jumps_up_and_falls_as_it_cools() {
        let early = spark_embers(3, 4, 0.1);
        assert_eq!(early.len(), 4 * 3);
        assert!(early.iter().all(|e| e.dy < 0.));
        assert!(early.iter().all(|e| e.heat > 0.8));
        assert!(early.iter().all(|e| e.alpha > 0. && e.dot > 0.));
        let late = spark_embers(3, 4, 0.95);
        assert!(late.iter().all(|e| e.alpha < 0.1));
        // Gravity wins on slow embers before the flight ends.
        assert!((0..8).any(|seed| spark_embers(seed, 4, 0.95).iter().any(|e| e.dy > 0.)));
        assert!(spark_embers(3, 4, 1.).is_empty());
    }

    #[test]
    fn a_spark_burst_is_the_same_every_frame_for_the_same_seed() {
        assert_eq!(spark_embers(7, 4, 0.3), spark_embers(7, 4, 0.3));
        assert_ne!(spark_embers(7, 4, 0.3), spark_embers(8, 4, 0.3));
        // The flare pops and is gone long before the embers land.
        assert!(spark_flare(7, 0.).is_some());
        assert!(spark_flare(7, 0.5).is_none());
    }

    #[test]
    fn a_bolt_is_a_zigzag_with_a_branch_that_reveals_and_fades() {
        let strokes = bolt_strokes(4);
        assert_eq!(strokes.len(), 2);
        assert_eq!(strokes[0][0], (0., 0.));
        assert!(strokes[1].len() >= 2);
        assert_eq!(strokes, bolt_strokes(4));
        // It climbs away from the caret and stays within a few dozen px.
        let (_, fy) = *strokes[0].last().unwrap();
        assert!(fy < 0.);
        // Compact: every point of the bolt stays close to the caret.
        let far = |(x, y): (f32, f32)| (x * x + y * y).sqrt();
        assert!(
            strokes.iter().flatten().all(|p| far(*p) < 50.),
            "{:?}",
            strokes
        );
        assert_eq!(bolt_reveal(0.), 0.);
        assert_eq!(bolt_reveal(0.5), 1.);
        assert_eq!(bolt_reveal(1.), 1.);
        assert_eq!(bolt_alpha(4, 1.), 0.);
        assert!(bolt_alpha(4, 0.1) > 0.);
        assert!(bolt_alpha(4, 0.95) < 0.2);
    }
}
