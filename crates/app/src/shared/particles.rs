//! Pixel particles: the sprites and dots the composer throws from its caret
//! while you type (sparks, lightning, kisses) and the welcome finale blows
//! from the rose. Which effect plays is a setting
//! (`gentle_core::composer_particles`).

use std::time::Duration;

use gentle_core::composer_particles::{self, ComposerParticles};
use gpui_kit::*;

use crate::shared::themes;

pub use gentle_core::composer_particles::noise;

/// No particle of any effect lives longer than this.
pub const LONGEST_LIFE: Duration = Duration::from_millis(900);

struct TypingChoice(ComposerParticles);

impl Global for TypingChoice {}

/// Read the saved choice for the composer's typing particles.
pub fn init(cx: &mut App) {
    let saved =
        themes::store_path().and_then(|path| themes::read_key(&path, composer_particles::KEY));
    cx.set_global(TypingChoice(ComposerParticles::from_json(saved.as_ref())));
}

/// The composer's typing particles as chosen in Configuration.
pub fn typing(cx: &App) -> ComposerParticles {
    cx.try_global::<TypingChoice>()
        .map_or_else(ComposerParticles::default, |c| c.0)
}

/// Choose and save what the composer throws as you type.
pub fn set_typing(choice: ComposerParticles, cx: &mut App) {
    cx.set_global(TypingChoice(choice));
    if let Some(path) = themes::store_path()
        && let Err(err) = themes::write_key(&path, composer_particles::KEY, choice.to_json())
    {
        eprintln!("gentle-shell-gpui: could not save the typing effect: {err}");
    }
}

/// Pixel lips: `#` the lips, `o` the line between them.
pub const LIPS: [&str; 6] = [
    "..###.###..",
    ".#########.",
    "###########",
    "#ooooooooo#",
    ".#########.",
    "..#######..",
];
/// A pixel heart.
pub const HEART: [&str; 6] = [
    ".##.##.", "#######", "#######", ".#####.", "..###..", "...#...",
];
/// A four-point flare: the white-hot star that pops at the caret as a burst
/// of sparks leaves.
pub const SPARK_STAR: [&str; 7] = [
    "...#...", "...#...", "..###..", "#######", "..###..", "...#...", "...#...",
];

/// Paint `sprite` centered on `center`, `dot` px per pixel.
pub fn paint_sprite(
    window: &mut Window,
    sprite: &[&str],
    center: Point<Pixels>,
    dot: f32,
    body: Hsla,
    line: Hsla,
) {
    let rows = sprite.len() as f32;
    let cols = sprite[0].len() as f32;
    let left = center.x - px(cols * dot / 2.);
    let top = center.y - px(rows * dot / 2.);
    for (y, row) in sprite.iter().enumerate() {
        for (x, cell) in row.chars().enumerate() {
            let color = match cell {
                '#' => body,
                'o' => line,
                _ => continue,
            };
            let origin = point(left + px(x as f32 * dot), top + px(y as f32 * dot));
            window.paint_quad(fill(
                Bounds::new(origin, size(px(dot * 0.9), px(dot * 0.9))),
                color,
            ));
        }
    }
}

/// Paint one square dot of `dot` px centered on `center`.
pub fn paint_dot(window: &mut Window, center: Point<Pixels>, dot: f32, color: Hsla) {
    window.paint_quad(fill(
        Bounds::new(
            point(center.x - px(dot / 2.), center.y - px(dot / 2.)),
            size(px(dot), px(dot)),
        ),
        color,
    ));
}

/// Paint the straight line from `a` to `b` as overlapping `width` px dots, so
/// a jagged bolt reads as one glowing wire.
pub fn paint_stroke(
    window: &mut Window,
    a: Point<Pixels>,
    b: Point<Pixels>,
    width: f32,
    color: Hsla,
) {
    let (dx, dy) = (b.x.as_f32() - a.x.as_f32(), b.y.as_f32() - a.y.as_f32());
    let len = (dx * dx + dy * dy).sqrt();
    if len <= f32::EPSILON {
        return;
    }
    let steps = (len / (width * 0.5).max(0.6)).ceil().max(1.) as usize;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        paint_dot(
            window,
            point(a.x + px(dx * t), a.y + px(dy * t)),
            width,
            color,
        );
    }
}
