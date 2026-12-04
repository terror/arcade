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
    Screen, Shake, Sound, Status,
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
      spot: "",
      text: "DRIFT THE CLOUD",
    },
    Lesson {
      cue: Cue::Watch,
      goal: Goal::Wait(4.0),
      spot: "",
      text: "HOLD STILL TO RAIN",
    },
    Lesson {
      cue: Cue::Watch,
      goal: Goal::Wait(3.0),
      spot: "",
      text: "REFILL OVER THE POND",
    },
  ],
  name: "Nimbus",
  plugin: |app| {
    app.add_plugins(Nimbus);
  },
  slug: "nimbus",
};
