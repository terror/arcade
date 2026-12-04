use {
  self::{
    berry::Berry, coil::Coil, hud::Hud, piece::Piece, pit::Pit, pulse::Pulse,
    skin::Skin, snake::Snake, step::Step,
  },
  bevy::{math::I16Vec2, prelude::*},
  engine::{
    Art, Bitmap, Controls, Cue, Direction, Game, Goal, Grid, Ink, Label,
    Lesson, Outcome, Phase, Readout, Result, Rng, Screen, Sound, Spot, Status,
  },
  std::{collections::VecDeque, f32::consts::FRAC_PI_2, time::Duration},
};

mod berry;
mod coil;
mod hud;
mod piece;
mod pit;
mod pulse;
mod skin;
mod snake;
mod step;

pub const GAME: Game = Game {
  controls: &[("W A S D", "Steer"), ("Space", "Start"), ("Esc", "Pause")],
  cover: Pit::cover,
  description: "Eat, grow, and keep out of your own way. Every berry makes you longer and faster.",
  lessons: &[
    Lesson {
      cue: Cue::CLIMB,
      goal: Goal::Changed("heading"),
      spot: "head",
      text: "TURN THE SNAKE",
    },
    Lesson {
      cue: Cue::STEER,
      goal: Goal::Changed("heading"),
      spot: "wall",
      text: "TURN AWAY FROM THE WALL",
    },
    Lesson {
      cue: Cue::STEER,
      goal: Goal::Gain("score", 1),
      spot: "berry",
      text: "EAT THE BERRY",
    },
  ],
  name: "Coil",
  plugin: |app| {
    app.add_plugins(Coil);
  },
  slug: "coil",
};
