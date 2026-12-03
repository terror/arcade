use {
  self::{
    board::Board, clock::Clock, hand::Hand, hud::Hud, piece::Piece,
    round::Round, skin::Skin, tile::Tile, tumble::Tumble, well::Well,
  },
  bevy::{math::I16Vec2, prelude::*},
  engine::{
    Art, Bitmap, Controls, Direction, Game, Goal, Grid, Ink, Label, Lesson,
    Lifetime, Outcome, Phase, Readout, Result, Rng, Screen, Sound, Status,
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
      goal: Goal::Changed("column"),
      text: "MOVE THE TRIO\nWITH A AND D",
    },
    Lesson {
      goal: Goal::Above("tiles", 0),
      text: "W TURNS IT. S DROPS IT",
    },
    Lesson {
      goal: Goal::Above("score", 0),
      text: "LINK FOUR OF A COLOUR\nTO POP THEM",
    },
  ],
  name: "Tumble",
  plugin: |app| {
    app.add_plugins(Tumble);
  },
  slug: "tumble",
};
