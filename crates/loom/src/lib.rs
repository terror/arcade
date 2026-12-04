use {
  self::{
    bench::Bench, hud::Hud, knot::Knot, lane::Lane, loom::Loom, ring::Ring,
    scarf::Scarf, shuttle::Shuttle, skin::Skin, spool::Spool, tally::Tally,
    warp::Warp,
  },
  bevy::{math::I16Vec2, prelude::*},
  engine::{
    Animation, Art, Bitmap, Burst, Canvas, Controls, Cue, Direction, Game,
    Goal, Ink, Label, Lesson, Outcome, Phase, Readout, Result, Rng, Screen,
    Shake, Sound, Spot, Status,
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
      cue: Cue::Keys(&[Direction::Left]),
      goal: Goal::Gain("rows", 1),
      spot: "left",
      text: "CATCH IT IN THE RING",
    },
    Lesson {
      cue: Cue::Watch,
      goal: Goal::Gain("streak", 3),
      spot: "left",
      text: "PRESS ONLY IN THE RING",
    },
    Lesson {
      cue: Cue::Keys(&[Direction::Right]),
      goal: Goal::Gain("rows", 1),
      spot: "right",
      text: "PRESS THE SIDE IT COMES FROM",
    },
    Lesson {
      cue: Cue::Tap,
      goal: Goal::Used,
      spot: "knot",
      text: "TIE THE GOLD KNOT",
    },
  ],
  name: "Loom",
  plugin: |app| {
    app.add_plugins(Loom);
  },
  slug: "loom",
};
