use {
  self::{
    arrival::Arrival, board::Board, critter::Critter, frog::Frog, hud::Hud,
    kind::Kind, passenger::Passenger, plank::Plank, raft::Raft, ripple::Ripple,
    shove::Shove, skin::Skin, tempo::Tempo, transient::Transient,
  },
  bevy::{math::I16Vec2, prelude::*},
  engine::{
    Animation, Art, Bitmap, Burst, Controls, Cue, Direction, Game, Glide, Goal,
    Grid, Ink, Label, Lesson, Lifetime, Outcome, Phase, Readout, Result, Rng,
    Screen, Shake, Sound, Status,
  },
  std::{
    collections::{HashMap, HashSet, VecDeque},
    mem,
  },
};

mod arrival;
mod board;
mod critter;
mod frog;
mod hud;
mod kind;
mod passenger;
mod plank;
mod raft;
mod ripple;
mod shove;
mod skin;
mod tempo;
mod transient;

pub const GAME: Game = Game {
  controls: &[
    ("W A S D", "Hop / Shove"),
    ("Space", "Wait"),
    ("Esc", "Pause"),
  ],
  cover: Board::cover,
  description: "Walk into the critters crowding your raft and shove them overboard, whole line and all. Hold your ground, or the next splash is you.",
  lessons: &[
    Lesson {
      cue: Cue::STEER,
      goal: Goal::Changed("frog"),
      spot: "",
      text: "HOP AROUND THE RAFT",
    },
    Lesson {
      cue: Cue::Watch,
      goal: Goal::Gain("splashed", 1),
      spot: "",
      text: "WALK INTO A CRITTER TO SHOVE",
    },
  ],
  name: "Shove",
  plugin: |app| {
    app.add_plugins(Shove);
  },
  slug: "shove",
};
