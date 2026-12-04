use {
  self::{
    chain::Chain, cord::Cord, cursor::Cursor, flare::Flare, flight::Flight,
    fuse::Fuse, hud::Hud, kind::Kind, launch::Launch, rack::Rack,
    rocket::Rocket, round::Round, skin::Skin, spark::Spark,
    spectator::Spectator, transient::Transient, wick::Wick, yard::Yard,
  },
  bevy::{math::I16Vec2, prelude::*},
  engine::{
    Animation, Art, Bitmap, Burst, Canvas, Controls, Cue, Direction, Game,
    Glide, Goal, Grid, Ink, Label, Lesson, Lifetime, Outcome, Phase, Readout,
    Result, Rng, Screen, Shake, Sound, Spot, Status,
  },
  std::{
    collections::{HashMap, HashSet, VecDeque},
    iter,
  },
};

mod chain;
mod cord;
mod cursor;
mod flare;
mod flight;
mod fuse;
mod hud;
mod kind;
mod launch;
mod rack;
mod rocket;
mod round;
mod skin;
mod spark;
mod spectator;
mod transient;
mod wick;
mod yard;

pub const GAME: Game = Game {
  controls: &[("W A S D", "Select"), ("Space", "Turn"), ("Esc", "Pause")],
  cover: Yard::cover,
  description: "Turn the arrow rockets before the fuse burns down, then watch the chain reaction you set up. Every round the crowd demands a longer chain.",
  lessons: &[
    Lesson {
      cue: Cue::Tap,
      goal: Goal::Gain("turns", 1),
      spot: "starter",
      text: "TURN THE GOLD ROCKET",
    },
    Lesson {
      cue: Cue::STEER,
      goal: Goal::Changed("cursor"),
      spot: "next",
      text: "MOVE TO THE NEXT ROCKET",
    },
    Lesson {
      cue: Cue::Watch,
      goal: Goal::Gain("aimed", 1),
      spot: "quota",
      text: "MAKE THE CHAIN REACH THE QUOTA",
    },
  ],
  name: "Fuse",
  plugin: |app| {
    app.add_plugins(Fuse);
  },
  slug: "fuse",
};
