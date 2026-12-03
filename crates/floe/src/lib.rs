use {
  self::{
    fish::Fish, floe::Floe, hud::Hud, ice::Ice, orca::Orca, penguin::Penguin,
    round::Round, sea::Sea, shoal::Shoal, skin::Skin, thaw::Thaw, tile::Tile,
    transient::Transient,
  },
  bevy::{math::I16Vec2, prelude::*},
  engine::{
    Animation, Art, Bitmap, Body, Burst, Canvas, Controls, Game, Glide, Goal,
    Grid, Ink, Label, Lesson, Lifetime, Motion, Outcome, Phase, Readout,
    Result, Rng, Screen, Shake, Sound, Status,
  },
  std::{collections::HashMap, f32::consts::FRAC_PI_2},
};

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
      goal: Goal::Above("cracked", 0),
      text: "SKATE WITH W A S D.\nICE CRACKS BEHIND YOU",
    },
    Lesson {
      goal: Goal::Above("fish", 0),
      text: "GRAB FISH. STAY OFF\nCRACKS AND OPEN WATER",
    },
  ],
  name: "Floe",
  plugin: |app| {
    app.add_plugins(Floe);
  },
  slug: "floe",
};
