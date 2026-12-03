use {
  self::{
    bench::Bench, hud::Hud, knot::Knot, lane::Lane, loom::Loom, ring::Ring,
    scarf::Scarf, shuttle::Shuttle, skin::Skin, spool::Spool, tally::Tally,
    warp::Warp,
  },
  bevy::{math::I16Vec2, prelude::*},
  engine::{
    Animation, Art, Bitmap, Burst, Canvas, Controls, Direction, Game, Goal,
    Ink, Label, Lesson, Outcome, Phase, Readout, Result, Rng, Screen, Shake,
    Sound, Status,
  },
  std::collections::HashMap,
};

mod bench;
mod hud;
mod knot;
mod lane;
mod loom;
mod ring;
mod scarf;
mod shuttle;
mod skin;
mod spool;
mod tally;
mod warp;

pub const GAME: Game = Game {
  controls: &[
    ("W A S D", "Catch"),
    ("Space", "Tie knot"),
    ("Esc", "Pause"),
  ],
  cover: Bench::cover,
  description: "Four shuttles cross the loom, each on a beat of its own. Catch them in the ring to weave your scarf before the threads tangle.",
  lessons: &[
    Lesson {
      goal: Goal::Above("rows", 0),
      text: "PRESS A SHUTTLE'S ARROW AS\nIT CROSSES THE RING",
    },
    Lesson {
      goal: Goal::Above("rows", 3),
      text: "A MISS OR A STRAY PRESS\nTANGLES THE THREAD",
    },
  ],
  name: "Loom",
  plugin: |app| {
    app.add_plugins(Loom);
  },
  slug: "loom",
};
