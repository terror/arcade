use {
  self::{
    blades::Blades, clock::Clock, garden::Garden, hedge::Hedge, hud::Hud,
    plaque::Plaque, round::Round, shape::Shape, shears::Shears, skin::Skin,
    snail::Snail, topiary::Topiary,
  },
  bevy::{math::I16Vec2, prelude::*},
  engine::{
    Animation, Art, Bitmap, Burst, Canvas, Controls, Cue, Direction, Game,
    Goal, Grid, Ink, Label, Lesson, Lifetime, Outcome, Phase, Readout, Result,
    Rng, Screen, Shake, Sound, Status,
  },
  std::collections::HashSet,
};

mod blades;
mod clock;
mod garden;
mod hedge;
mod hud;
mod plaque;
mod round;
mod shape;
mod shears;
mod skin;
mod snail;
mod topiary;

pub const GAME: Game = Game {
  controls: &[
    ("W A S D", "Move shears"),
    ("Space", "Snip"),
    ("Esc", "Pause"),
  ],
  cover: Garden::cover,
  description: "Trim a hedge that will not stop growing into the shape the snail judge has commissioned. Match the outline before the snail arrives or be sacked.",
  lessons: &[
    Lesson {
      cue: Cue::STEER,
      goal: Goal::Used,
      spot: "",
      text: "MOVE THE SHEARS",
    },
    Lesson {
      cue: Cue::Hold,
      goal: Goal::Gain("snips", 1),
      spot: "",
      text: "HOLD SPACE TO SNIP",
    },
    Lesson {
      cue: Cue::Watch,
      goal: Goal::Wait(4.0),
      spot: "",
      text: "TRIM TO THE DOTTED SHAPE",
    },
  ],
  name: "Topiary",
  plugin: |app| {
    app.add_plugins(Topiary);
  },
  slug: "topiary",
};
