use {
  self::{
    berry::Berry, coil::Coil, hud::Hud, piece::Piece, pit::Pit, pulse::Pulse,
    skin::Skin, snake::Snake, step::Step,
  },
  bevy::{math::I16Vec2, prelude::*},
  engine::{
    Art, Bitmap, Controls, Direction, Game, Goal, Grid, Ink, Label, Lesson,
    Outcome, Phase, Readout, Result, Rng, Screen, Sound, Status,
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
      goal: Goal::Changed("heading"),
      text: "STEER WITH W A S D",
    },
    Lesson {
      goal: Goal::Above("score", 0),
      text: "EAT BERRIES TO GROW.\nDON'T HIT YOURSELF",
    },
  ],
  name: "Coil",
  plugin: |app| {
    app.add_plugins(Coil);
  },
  slug: "coil",
};
