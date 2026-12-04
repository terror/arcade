use {
  self::{
    beacon::Beacon, fish::Fish, floe::Floe, hud::Hud, ice::Ice, orca::Orca,
    penguin::Penguin, round::Round, sea::Sea, shoal::Shoal, skin::Skin,
    thaw::Thaw, tile::Tile, transient::Transient,
  },
  bevy::{math::I16Vec2, prelude::*},
  engine::{
    Animation, Art, Bitmap, Body, Burst, Canvas, Controls, Cue, Direction,
    Game, Glide, Goal, Grid, Ink, Label, Lesson, Lifetime, Motion, Outcome,
    Phase, Readout, Result, Rng, Screen, Shake, Sound, Spot, Status,
  },
  std::{collections::HashMap, f32::consts::FRAC_PI_2},
};

mod beacon;
mod fish;
mod floe;
mod hud;
mod ice;
mod orca;
mod penguin;
mod round;
mod sea;
mod shoal;
mod skin;
mod thaw;
mod tile;
mod transient;

pub const GAME: Game = Game {
  controls: &[
    ("W A S D", "Skate"),
    ("Space", "Belly-slide"),
    ("Esc", "Pause"),
  ],
  cover: Sea::cover,
  description: "Skate a slippery penguin across ice that cracks behind every step. Belly-slide through fish for combos before the floe melts away.",
  lessons: &[
    Lesson {
      cue: Cue::Keys(&[Direction::Right]),
      goal: Goal::Gain("cracked", 1),
      spot: "catch",
      text: "SKATE TOWARD THE FISH",
    },
    Lesson {
      cue: Cue::STEER,
      goal: Goal::Changed("peril"),
      spot: "water",
      text: "TURN BACK FROM THE WATER",
    },
    Lesson {
      cue: Cue::Watch,
      goal: Goal::Gain("fish", 1),
      spot: "catch",
      text: "EAT A FISH TO SCORE",
    },
    Lesson {
      cue: Cue::Tap,
      goal: Goal::Gain("bonus", 1),
      spot: "prey",
      text: "BELLY-SLIDE THROUGH THE FISH",
    },
  ],
  name: "Floe",
  plugin: |app| {
    app.add_plugins(Floe);
  },
  slug: "floe",
};
