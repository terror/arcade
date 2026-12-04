use {
  self::{
    cloud::Cloud, droplet::Droplet, fate::Fate, garden::Garden, hud::Hud,
    kind::Kind, mood::Mood, nimbus::Nimbus, planter::Planter, pot::Pot,
    round::Round, sill::Sill, skin::Skin, tank::Tank, transient::Transient,
  },
  bevy::prelude::*,
  engine::{
    Animation, Art, Bitmap, Body, Burst, Canvas, Controls, Cue, Game, Goal,
    Ink, Label, Lesson, Lifetime, Motion, Outcome, Phase, Readout, Result, Rng,
    Screen, Shake, Sound, Spot, Status,
  },
};

mod cloud;
mod droplet;
mod fate;
mod garden;
mod hud;
mod kind;
mod mood;
mod nimbus;
mod planter;
mod pot;
mod round;
mod sill;
mod skin;
mod tank;
mod transient;

pub const GAME: Game = Game {
  controls: &[("A / D", "Drift"), ("Release", "Rain"), ("Esc", "Pause")],
  cover: Sill::cover,
  description: "A little raincloud can only rain while it holds still. Water the windowsill before the sun parches it, and never linger over a cactus.",
  lessons: &[
    Lesson {
      cue: Cue::SIDES,
      goal: Goal::Changed("x"),
      spot: "cloud",
      text: "DRIFT THE CLOUD",
    },
    Lesson {
      cue: Cue::SIDES,
      goal: Goal::Gain("streak", 10),
      spot: "pot",
      text: "STOP OVER A POT TO RAIN",
    },
    Lesson {
      cue: Cue::SIDES,
      goal: Goal::Gain("water", 30),
      spot: "pond",
      text: "REFILL OVER THE POND",
    },
    Lesson {
      cue: Cue::SIDES,
      goal: Goal::Gain("streak", 10),
      spot: "cactus",
      text: "WATER FLOWERS, NOT THE CACTUS",
    },
  ],
  name: "Nimbus",
  plugin: |app| {
    app.add_plugins(Nimbus);
  },
  slug: "nimbus",
};
