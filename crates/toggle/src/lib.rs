use {
  self::{
    aim::Aim, ball::Ball, board::Board, clock::Clock, cup::Cup, face::Face,
    funnel::Funnel, gauge::Gauge, hopper::Hopper, hud::Hud, lattice::Lattice,
    lean::Lean, paddle::Paddle, preview::Preview, round::Round, skin::Skin,
    slot::Slot, temper::Temper, toggle::Toggle, transient::Transient,
  },
  bevy::{math::I16Vec2, prelude::*},
  engine::{
    Animation, Art, Bitmap, Burst, Controls, Cue, Direction, Game, Glide, Goal,
    Grid, Ink, Label, Lesson, Lifetime, Motion, Outcome, Phase, Readout,
    Result, Rng, Screen, Shake, Sound, Spot, Status,
  },
  std::{
    collections::{HashMap, VecDeque},
    time::Duration,
  },
};

mod aim;
mod ball;
mod board;
mod clock;
mod cup;
mod face;
mod funnel;
mod gauge;
mod hopper;
mod hud;
mod lattice;
mod lean;
mod paddle;
mod preview;
mod round;
mod skin;
mod slot;
mod temper;
mod toggle;
mod transient;

pub const GAME: Game = Game {
  controls: &[
    ("A / D", "Move"),
    ("W / S", "Cycle"),
    ("Space", "Drop"),
    ("Esc", "Pause"),
  ],
  cover: Board::cover,
  description: "Drop gumballs through a lattice of flip-flop paddles to feed the matching monsters. Every paddle reverses after a pass, so read the machine before the timer runs out.",
  lessons: &[
    Lesson {
      cue: Cue::Tap,
      goal: Goal::Gain("score", 1),
      spot: "aim",
      text: "FEED THE MATCHING MONSTER",
    },
    Lesson {
      cue: Cue::SIDES,
      goal: Goal::Gain("score", 1),
      spot: "aim",
      text: "AIM AT THE MATCHING MONSTER",
    },
    Lesson {
      cue: Cue::CLIMB,
      goal: Goal::Gain("score", 1),
      spot: "aim",
      text: "SWAP TO A GUMBALL THAT FITS",
    },
    Lesson {
      cue: Cue::Watch,
      goal: Goal::Gain("streak", 2),
      spot: "streak",
      text: "KEEP THE STREAK GOING",
    },
  ],
  name: "Toggle",
  plugin: |app| {
    app.add_plugins(Toggle);
  },
  slug: "toggle",
};
