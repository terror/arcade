use {
  self::{
    board::Board, clock::Clock, hand::Hand, hud::Hud, piece::Piece,
    round::Round, skin::Skin, tile::Tile, tumble::Tumble, well::Well,
  },
  bevy::{math::I16Vec2, prelude::*},
  engine::{
    Art, Bitmap, Controls, Cue, Direction, Game, Goal, Grid, Ink, Label,
    Lesson, Lifetime, Outcome, Phase, Readout, Result, Rng, Screen, Sound,
    Status,
  },
  std::{
    collections::{HashMap, HashSet},
    mem,
    time::Duration,
  },
};

mod board;
mod clock;
mod hand;
mod hud;
mod piece;
mod round;
mod skin;
mod tile;
mod tumble;
mod well;

pub const GAME: Game = Game {
  controls: &[
    ("A / D", "Move"),
    ("W", "Turn"),
    ("S", "Drop"),
    ("Esc", "Pause"),
  ],
  cover: Board::cover,
  description: "Stack falling trios and link four of a colour to pop them. Plan the chain reactions before the well fills.",
  lessons: &[
    Lesson {
      cue: Cue::SIDES,
      goal: Goal::Changed("column"),
      spot: "",
      text: "MOVE THE FALLING TRIO",
    },
    Lesson {
      cue: Cue::Keys(&[Direction::Up]),
      goal: Goal::Used,
      spot: "",
      text: "TURN IT",
    },
    Lesson {
      cue: Cue::Keys(&[Direction::Down]),
      goal: Goal::Gain("score", 1),
      spot: "",
      text: "DROP IT. LINK FOUR TO POP",
    },
  ],
  name: "Tumble",
  plugin: |app| {
    app.add_plugins(Tumble);
  },
  slug: "tumble",
};
