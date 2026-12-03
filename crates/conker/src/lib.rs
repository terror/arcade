use {
  self::{
    conker::Conker, cord::Cord, hud::Hud, kid::Kid, kind::Kind, nest::Nest,
    nut::Nut, pest::Pest, round::Round, skin::Skin, yard::Yard,
  },
  bevy::{math::I16Vec2, prelude::*},
  engine::{
    Animation, Art, Bitmap, Burst, Canvas, Controls, Game, Goal, Ink, Label,
    Lesson, Lifetime, Outcome, Phase, Readout, Result, Rng, Screen, Shake,
    Sound, Status,
  },
  std::f32::consts::TAU,
};

mod conker;
mod cord;
mod hud;
mod kid;
mod kind;
mod nest;
mod nut;
mod pest;
mod round;
mod skin;
mod yard;

pub const GAME: Game = Game {
  controls: &[("W A S D", "Run"), ("Circle", "Whirl"), ("Esc", "Pause")],
  cover: Yard::cover,
  description: "Run rings around the yard to whip your conker up to speed. Only a fast conker cracks the wasps and spiky husks closing in.",
  lessons: &[
    Lesson {
      goal: Goal::Changed("x"),
      text: "RUN WITH W A S D",
    },
    Lesson {
      goal: Goal::Above("speed", 60),
      text: "RUN IN CIRCLES TO\nWHIRL THE CONKER",
    },
    Lesson {
      goal: Goal::Above("score", 0),
      text: "ONLY A FAST CONKER\nCRACKS A WASP",
    },
  ],
  name: "Conker",
  plugin: |app| {
    app.add_plugins(Conker);
  },
  slug: "conker",
};
