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
    Art, Bitmap, Controls, Game, Ink, Label, Outcome, Phase, Result, Rng,
    Screen, Status,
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
  name: "Rally",
  plugin: |app| {
    app.add_plugins(Rally);
  },
  slug: "rally",
};
