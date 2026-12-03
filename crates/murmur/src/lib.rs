use {
  self::{
    clock::Clock, gauge::Gauge, hawk::Hawk, hud::Hud, leader::Leader,
    murmur::Murmur, omen::Omen, round::Round, scatter::Scatter, skin::Skin,
    sky::Sky, stage::Stage, starling::Starling, stray::Stray,
    transient::Transient,
  },
  bevy::{math::I16Vec2, prelude::*},
  engine::{
    Animation, Art, Bitmap, Body, Burst, Canvas, Controls, Game, Goal, Ink,
    Label, Lesson, Motion, Outcome, Phase, Readout, Result, Rng, Screen, Shake,
    Sound, Status,
  },
  std::time::Duration,
};

mod clock;
mod gauge;
mod hawk;
mod hud;
mod leader;
mod murmur;
mod omen;
mod round;
mod scatter;
mod skin;
mod sky;
mod stage;
mod starling;
mod stray;
mod transient;

pub const GAME: Game = Game {
  controls: &[("W A S D", "Fly"), ("Space", "Scatter"), ("Esc", "Pause")],
  cover: Sky::cover,
  description: "Lead a murmuration of starlings through a sky full of diving hawks. Gather strays, scatter at the last moment, and bring the flock home to roost.",
  lessons: &[
    Lesson {
      goal: Goal::Changed("x"),
      text: "FLY WITH W A S D",
    },
    Lesson {
      goal: Goal::Above("recruits", 0),
      text: "SWEEP UP WHITE STRAYS\nTO GROW THE FLOCK",
    },
    Lesson {
      goal: Goal::Wait(3.0),
      text: "HAWKS DIVE FROM THE MARKER.\nSPACE SCATTERS THE FLOCK",
    },
  ],
  name: "Murmur",
  plugin: |app| {
    app.add_plugins(Murmur);
  },
  slug: "murmur",
};
