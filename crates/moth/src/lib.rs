use {
  self::{
    climb::Climb, course::Course, firefly::Firefly, flier::Flier, grip::Grip,
    hud::Hud, kind::Kind, lantern::Lantern, moth::Moth, prop::Prop, skin::Skin,
    sky::Sky,
  },
  bevy::{math::I16Vec2, prelude::*},
  engine::{
    Animation, Art, Bitmap, Burst, Controls, Game, Goal, Grid, Ink, Label,
    Lesson, Outcome, Phase, Readout, Result, Rng, Screen, Shake, Sound, Status,
    approach,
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
      goal: Goal::Changed("held"),
      text: "HOLD SPACE TO ORBIT\nA LANTERN",
    },
    Lesson {
      goal: Goal::Above("flights", 0),
      text: "LET GO TO FLING YOURSELF\nAT THE NEXT LIGHT",
    },
    Lesson {
      goal: Goal::Above("height", 20),
      text: "CLIMB. LANTERNS BURN OUT\nSO KEEP MOVING",
    },
  ],
  name: "Moth",
  plugin: |app| {
    app.add_plugins(Moth);
  },
  slug: "moth",
};
