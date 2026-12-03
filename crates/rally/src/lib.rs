use {
  self::{
    ball::Ball, court::Court, paddle::Paddle, rally::Rally, score::Score,
    serve::Serve, side::Side, tally::Tally,
  },
  bevy::{
    prelude::*,
    shape::{Aabb2d, IntersectsVolume},
  },
  engine::{
    Art, Bitmap, Controls, Game, Goal, Ink, Label, Lesson, Outcome, Phase,
    Result, Rng, Screen, Sound, Status,
  },
};

mod ball;
mod court;
mod paddle;
mod rally;
mod score;
mod serve;
mod side;
mod tally;

pub const GAME: Game = Game {
  controls: &[("W / S", "Move"), ("Space", "Start"), ("Esc", "Pause")],
  cover: Court::cover,
  description: "Keep the ball in play and outlast the machine. First to seven takes the match.",
  lessons: &[
    Lesson {
      goal: Goal::Wait(4.0),
      text: "MOVE YOUR PADDLE\nWITH W AND S",
    },
    Lesson {
      goal: Goal::Above("player", 0),
      text: "GET THE BALL PAST THE\nMACHINE. FIRST TO SEVEN",
    },
  ],
  name: "Rally",
  plugin: |app| {
    app.add_plugins(Rally);
  },
  slug: "rally",
};
