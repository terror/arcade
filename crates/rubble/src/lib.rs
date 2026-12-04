use {
  self::{
    ball::Ball, brick::Brick, field::Field, hud::Hud, level::Level,
    paddle::Paddle, progress::Progress, rubble::Rubble, serve::Serve,
  },
  bevy::{
    prelude::*,
    shape::{Aabb2d, IntersectsVolume},
  },
  engine::{
    Art, Bitmap, Controls, Cue, Game, Goal, Ink, Lesson, Outcome, Phase,
    Readout, Result, Rng, Screen, Sound, Spot, Status,
  },
  std::collections::HashMap,
};

mod ball;
mod brick;
mod field;
mod hud;
mod level;
mod paddle;
mod progress;
mod rubble;
mod serve;

pub const GAME: Game = Game {
  controls: &[("A / D", "Move"), ("Space", "Start"), ("Esc", "Pause")],
  cover: Field::cover,
  description: "Knock down every wall with one ball and a steady hand. Three misses and it is over.",
  lessons: &[
    Lesson {
      cue: Cue::SIDES,
      goal: Goal::Used,
      spot: "paddle",
      text: "SLIDE THE PADDLE",
    },
    Lesson {
      cue: Cue::Watch,
      goal: Goal::Gain("returns", 2),
      spot: "ball",
      text: "BOUNCE THE BALL BACK",
    },
    Lesson {
      cue: Cue::Watch,
      goal: Goal::Gain("score", 20),
      spot: "score",
      text: "BREAK BRICKS TO SCORE",
    },
  ],
  name: "Rubble",
  plugin: |app| {
    app.add_plugins(Rubble);
  },
  slug: "rubble",
};
