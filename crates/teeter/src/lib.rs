use {
  self::{
    cafe::Cafe, crown::Crown, dish::Dish, hud::Hud, kind::Kind,
    kitchen::Kitchen, score::Score, skin::Skin, teeter::Teeter, tier::Tier,
    tower::Tower, transient::Transient, waiter::Waiter,
  },
  bevy::{math::I16Vec2, prelude::*},
  engine::{
    Animation, Art, Bitmap, Body, Burst, Controls, Cue, Game, Goal, Ink, Label,
    Lesson, Motion, Outcome, Phase, Readout, Result, Rng, Screen, Shake, Sound,
    Spot, Status,
  },
  std::f32::consts::FRAC_PI_3,
};

mod cafe;
mod crown;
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
      cue: Cue::SIDES,
      goal: Goal::Changed("x"),
      spot: "tower",
      text: "RIDE LEFT AND RIGHT",
    },
    Lesson {
      cue: Cue::SIDES,
      goal: Goal::Gain("saves", 3),
      spot: "tower",
      text: "DRIVE UNDER THE LEAN",
    },
    Lesson {
      cue: Cue::Watch,
      goal: Goal::Gain("score", 1),
      spot: "dish",
      text: "CATCH THE DISH ON TOP",
    },
  ],
  name: "Teeter",
  plugin: |app| {
    app.add_plugins(Teeter);
  },
  slug: "teeter",
};
