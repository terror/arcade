use {
  self::{
    barrage::Barrage, bomb::Bomb, drone::Drone, hud::Hud, kind::Kind,
    progress::Progress, reload::Reload, ship::Ship, shot::Shot, skin::Skin,
    sky::Sky, swarm::Swarm, transient::Transient,
  },
  bevy::{math::I16Vec2, prelude::*},
  engine::{
    Animation, Art, Bitmap, Controls, Game, Grid, Ink, Lifetime, Outcome,
    Phase, Readout, Result, Rng, Screen, Status,
  },
};

mod barrage;
mod bomb;
mod drone;
mod hud;
mod kind;
mod progress;
mod reload;
mod ship;
mod shot;
mod skin;
mod sky;
mod swarm;
mod transient;

pub const GAME: Game = Game {
  controls: &[("A / D", "Move"), ("Space", "Fire"), ("Esc", "Pause")],
  cover: Sky::cover,
  description: "Hold the line against a weaving swarm. Keep firing, keep moving, and never let them land.",
  name: "Barrage",
  plugin: |app| {
    app.add_plugins(Barrage);
  },
  slug: "barrage",
};
