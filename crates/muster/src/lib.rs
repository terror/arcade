use {
  self::{
    daylight::Daylight, depth::Depth, dog::Dog, gait::Gait, hud::Hud,
    kind::Kind, meadow::Meadow, mood::Mood, muster::Muster, pen::Pen,
    round::Round, sheep::Sheep, skin::Skin, transient::Transient, wolf::Wolf,
  },
  bevy::{math::I16Vec2, prelude::*},
  engine::{
    Animation, Art, Bitmap, Burst, Controls, Game, Goal, Ink, Label, Lesson,
    Lifetime, Outcome, Phase, Readout, Result, Rng, Screen, Shake, Sound,
    Status,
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
  lessons: &[
    Lesson {
      goal: Goal::Changed("x"),
      text: "RUN WITH W A S D",
    },
    Lesson {
      goal: Goal::Above("round", 1),
      text: "SHEEP FLEE FROM YOU.\nDRIVE THEM INTO THE PEN",
    },
    Lesson {
      goal: Goal::Above("barks", 0),
      text: "SPACE BARKS TO SHIFT\nA STUBBORN ONE",
    },
  ],
  name: "Muster",
  plugin: |app| {
    app.add_plugins(Muster);
  },
  slug: "muster",
};
