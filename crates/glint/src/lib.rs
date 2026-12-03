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
    Goal, Grid, Ink, Label, Lesson, Lifetime, Outcome, Phase, Readout, Result,
    Rng, Screen, Shake, Sound, Status,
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
  lessons: &[
    Lesson {
      goal: Goal::Changed("beam"),
      text: "AIM WITH W A S D.\nSPACE FLIPS A MIRROR",
    },
    Lesson {
      goal: Goal::Above("bloomed", 0),
      text: "KEEP A SEEDLING IN THE\nBEAM UNTIL IT BLOOMS",
    },
  ],
  name: "Glint",
  plugin: |app| {
    app.add_plugins(Glint);
  },
  slug: "glint",
};
