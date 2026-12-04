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
    Art, Bitmap, Controls, Cue, Game, Goal, Ink, Label, Lesson, Outcome, Phase,
    Result, Rng, Screen, Sound, Spot, Status,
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
      cue: Cue::CLIMB,
      goal: Goal::Used,
      spot: "paddle",
      text: "MOVE YOUR PADDLE",
    },
    Lesson {
      cue: Cue::Watch,
      goal: Goal::Gain("returns", 2),
      spot: "ball",
      text: "HIT THE BALL BACK",
    },
    Lesson {
      cue: Cue::CLIMB,
      goal: Goal::Gain("edges", 1),
      spot: "paddle",
      text: "HIT IT WITH THE PADDLE EDGE",
    },
    Lesson {
      cue: Cue::Watch,
      goal: Goal::Gain("player", 1),
      spot: "machine",
      text: "GET IT PAST THE MACHINE",
    },
  ],
  name: "Rally",
  plugin: |app| {
    app.add_plugins(Rally);
  },
  slug: "rally",
};
