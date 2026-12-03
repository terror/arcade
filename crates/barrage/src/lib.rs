use {
  self::{
    barrage::Barrage, bomb::Bomb, drone::Drone, hud::Hud, kind::Kind,
    progress::Progress, reload::Reload, ship::Ship, shot::Shot, skin::Skin,
    sky::Sky, swarm::Swarm, transient::Transient,
  },
  bevy::{math::I16Vec2, prelude::*},
  engine::{
    Animation, Art, Bitmap, Controls, Game, Goal, Grid, Ink, Lesson, Lifetime,
    Outcome, Phase, Readout, Result, Rng, Screen, Sound, Status,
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
  lessons: &[
    Lesson {
      goal: Goal::Wait(3.0),
      text: "MOVE WITH A AND D",
    },
    Lesson {
      goal: Goal::Above("score", 0),
      text: "SPACE FIRES. CLEAR THE\nSWARM BEFORE IT LANDS",
    },
  ],
  name: "Barrage",
  plugin: |app| {
    app.add_plugins(Barrage);
  },
  slug: "barrage",
};
