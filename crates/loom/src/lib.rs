use {
  self::{
    bench::Bench, hud::Hud, knot::Knot, lane::Lane, loom::Loom, ring::Ring,
    scarf::Scarf, shuttle::Shuttle, skin::Skin, spool::Spool, tally::Tally,
    warp::Warp,
  },
  bevy::{math::I16Vec2, prelude::*},
  engine::{
    Animation, Art, Bitmap, Burst, Canvas, Controls, Direction, Game, Ink,
    Label, Outcome, Phase, Readout, Result, Rng, Screen, Shake, Status,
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
  name: "Loom",
  plugin: |app| {
    app.add_plugins(Loom);
  },
  slug: "loom",
};
