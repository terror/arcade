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
    Art, Bitmap, Controls, Game, Goal, Ink, Lesson, Outcome, Phase, Readout,
    Result, Rng, Screen, Sound, Status,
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
      goal: Goal::Wait(4.0),
      text: "SLIDE THE PADDLE\nWITH A AND D",
    },
    Lesson {
      goal: Goal::Above("score", 0),
      text: "KEEP THE BALL UP AND\nKNOCK OUT EVERY BRICK",
    },
  ],
  name: "Rubble",
  plugin: |app| {
    app.add_plugins(Rubble);
  },
  slug: "rubble",
};
