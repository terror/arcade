use {
  self::{
    barrage::Barrage, bomb::Bomb, drone::Drone, hud::Hud, kind::Kind,
    progress::Progress, reload::Reload, ship::Ship, shot::Shot, skin::Skin,
    sky::Sky, swarm::Swarm, transient::Transient,
  },
  bevy::{math::I16Vec2, prelude::*},
  engine::{
    Animation, Art, Bitmap, Controls, Cue, Game, Goal, Grid, Ink, Lesson,
    Lifetime, Outcome, Phase, Readout, Result, Rng, Screen, Sound, Spot,
    Status,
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
      cue: Cue::Hold,
      goal: Goal::Gain("score", 1),
      spot: "ship",
      text: "HOLD TO FIRE",
    },
    Lesson {
      cue: Cue::SIDES,
      goal: Goal::Gain("dodged", 1),
      spot: "bomb",
      text: "DODGE THE BOMB",
    },
    Lesson {
      cue: Cue::Watch,
      goal: Goal::Gain("score", 100),
      spot: "drone",
      text: "SHOOT THEM BEFORE THEY LAND",
    },
  ],
  name: "Barrage",
  plugin: |app| {
    app.add_plugins(Barrage);
  },
  slug: "barrage",
};
