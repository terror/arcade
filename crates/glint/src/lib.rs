use {
  self::{
    beam::Beam, cursor::Cursor, glint::Glint, house::House, hud::Hud,
    kind::Kind, look::Look, mirrors::Mirrors, mood::Mood, plant::Plant,
    plot::Plot, reticle::Reticle, skin::Skin, sower::Sower, stage::Stage,
    tally::Tally, tilt::Tilt,
  },
  bevy::{math::I16Vec2, prelude::*},
  engine::{
    Animation, Art, Bitmap, Body, Burst, Canvas, Controls, Direction, Game,
    Grid, Ink, Label, Lifetime, Outcome, Phase, Readout, Result, Rng, Screen,
    Shake, Status,
  },
  std::collections::{HashMap, HashSet},
};

mod beam;
mod cursor;
mod glint;
mod house;
mod hud;
mod kind;
mod look;
mod mirrors;
mod mood;
mod plant;
mod plot;
mod reticle;
mod skin;
mod sower;
mod stage;
mod tally;
mod tilt;

pub const GAME: Game = Game {
  controls: &[
    ("W A S D", "Aim"),
    ("Space", "Flip mirror"),
    ("Esc", "Pause"),
  ],
  cover: House::cover,
  description: "Flip mirrors to bounce a single sunbeam around the greenhouse. Keep the fussy seedlings lit, keep the mushrooms in the shade, and choose who to betray.",
  name: "Glint",
  plugin: |app| {
    app.add_plugins(Glint);
  },
  slug: "glint",
};
