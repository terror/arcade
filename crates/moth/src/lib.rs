use {
  self::{
    climb::Climb, course::Course, firefly::Firefly, flier::Flier, grip::Grip,
    hud::Hud, kind::Kind, lantern::Lantern, moth::Moth, prop::Prop, skin::Skin,
    sky::Sky,
  },
  bevy::{math::I16Vec2, prelude::*},
  engine::{
    Animation, Art, Bitmap, Burst, Controls, Cue, Game, Goal, Grid, Ink, Label,
    Lesson, Outcome, Phase, Readout, Result, Rng, Screen, Shake, Sound, Spot,
    Status, approach,
  },
};

mod climb;
mod course;
mod firefly;
mod flier;
mod grip;
mod hud;
mod kind;
mod lantern;
mod moth;
mod prop;
mod skin;
mod sky;

pub const GAME: Game = Game {
  controls: &[
    ("Hold Space", "Orbit"),
    ("Release", "Fling"),
    ("Esc", "Pause"),
  ],
  cover: Sky::cover,
  description: "A hopeless moth climbs the night by circling lanterns and flinging itself at the next one. Let go at the right moment, and never trust a light that flickers.",
  lessons: &[
    Lesson {
      cue: Cue::Hold,
      goal: Goal::Changed("held"),
      spot: "moth",
      text: "HOLD TO GRIP THE LIGHT",
    },
    Lesson {
      cue: Cue::Release,
      goal: Goal::Gain("flights", 1),
      spot: "aim",
      text: "LET GO TO FLY TO THAT LIGHT",
    },
    Lesson {
      cue: Cue::Hold,
      goal: Goal::Gain("hops", 1),
      spot: "catch",
      text: "HOLD AGAIN TO CATCH IT",
    },
    Lesson {
      cue: Cue::Release,
      goal: Goal::Gain("hops", 1),
      spot: "aim",
      text: "LEAVE BEFORE IT BURNS OUT",
    },
  ],
  name: "Moth",
  plugin: |app| {
    app.add_plugins(Moth);
  },
  slug: "moth",
};
