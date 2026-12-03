use {
  self::{
    chain::Chain, cord::Cord, cursor::Cursor, flare::Flare, flight::Flight,
    fuse::Fuse, hud::Hud, kind::Kind, launch::Launch, rack::Rack,
    rocket::Rocket, round::Round, skin::Skin, spark::Spark,
    spectator::Spectator, transient::Transient, wick::Wick, yard::Yard,
  },
  bevy::{math::I16Vec2, prelude::*},
  engine::{
    Animation, Art, Bitmap, Burst, Canvas, Controls, Direction, Game, Glide,
    Goal, Grid, Ink, Label, Lesson, Lifetime, Outcome, Phase, Readout, Result,
    Rng, Screen, Shake, Sound, Status,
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
      goal: Goal::Changed("cursor"),
      text: "PICK A ROCKET\nWITH W A S D",
    },
    Lesson {
      goal: Goal::Above("round", 1),
      text: "SPACE TURNS IT. THE GOLD\nROCKET STARTS THE CHAIN",
    },
    Lesson {
      goal: Goal::Wait(2.0),
      text: "EVERY CHAIN MUST BEAT\nTHE CROWD'S QUOTA",
    },
  ],
  name: "Fuse",
  plugin: |app| {
    app.add_plugins(Fuse);
  },
  slug: "fuse",
};
