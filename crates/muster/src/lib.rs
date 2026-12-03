use {
  self::{
    daylight::Daylight, depth::Depth, dog::Dog, gait::Gait, hud::Hud,
    kind::Kind, meadow::Meadow, mood::Mood, muster::Muster, pen::Pen,
    round::Round, sheep::Sheep, skin::Skin, transient::Transient, wolf::Wolf,
  },
  bevy::{math::I16Vec2, prelude::*},
  engine::{
    Animation, Art, Bitmap, Burst, Controls, Game, Ink, Label, Lifetime,
    Outcome, Phase, Readout, Result, Rng, Screen, Shake, Status,
  },
  std::{f32::consts::TAU, iter, time::Duration},
};

mod daylight;
mod depth;
mod dog;
mod gait;
mod hud;
mod kind;
mod meadow;
mod mood;
mod muster;
mod pen;
mod round;
mod sheep;
mod skin;
mod transient;
mod wolf;

pub const GAME: Game = Game {
  controls: &[("W A S D", "Run"), ("Space", "Bark"), ("Esc", "Pause")],
  cover: Meadow::cover,
  description: "Round up a flock with opinions and drive it through the gate before dusk. Bark to shift the sulkers, lure the goat, and see off the wolf.",
  name: "Muster",
  plugin: |app| {
    app.add_plugins(Muster);
  },
  slug: "muster",
};
