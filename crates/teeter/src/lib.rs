use {
  self::{
    cafe::Cafe, dish::Dish, hud::Hud, kind::Kind, kitchen::Kitchen,
    score::Score, skin::Skin, teeter::Teeter, tier::Tier, tower::Tower,
    transient::Transient, waiter::Waiter,
  },
  bevy::{math::I16Vec2, prelude::*},
  engine::{
    Animation, Art, Bitmap, Body, Burst, Controls, Game, Goal, Ink, Label,
    Lesson, Motion, Outcome, Phase, Readout, Result, Rng, Screen, Shake, Sound,
    Status,
  },
  std::f32::consts::FRAC_PI_3,
};

mod cafe;
mod dish;
mod hud;
mod kind;
mod kitchen;
mod score;
mod skin;
mod teeter;
mod tier;
mod tower;
mod transient;
mod waiter;

pub const GAME: Game = Game {
  controls: &[("A / D", "Ride"), ("Esc", "Pause")],
  cover: Cafe::cover,
  description: "Ride a unicycle under a teetering tower of crockery and catch whatever the kitchen lobs. Drive under the lean before it all comes down.",
  lessons: &[
    Lesson {
      goal: Goal::Changed("x"),
      text: "RIDE WITH A AND D",
    },
    Lesson {
      goal: Goal::Wait(4.0),
      text: "DRIVE UNDER THE LEAN TO\nKEEP THE TOWER UP",
    },
    Lesson {
      goal: Goal::Above("score", 0),
      text: "CATCH WHAT THE KITCHEN\nLOBS ON TOP",
    },
  ],
  name: "Teeter",
  plugin: |app| {
    app.add_plugins(Teeter);
  },
  slug: "teeter",
};
