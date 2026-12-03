use {
  self::{
    conker::Conker, cord::Cord, hud::Hud, kid::Kid, kind::Kind, nest::Nest,
    nut::Nut, pest::Pest, round::Round, skin::Skin, yard::Yard,
  },
  bevy::{math::I16Vec2, prelude::*},
  engine::{
    Animation, Art, Bitmap, Burst, Canvas, Controls, Game, Ink, Label,
    Lifetime, Outcome, Phase, Readout, Result, Rng, Screen, Shake, Status,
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
  name: "Conker",
  plugin: |app| {
    app.add_plugins(Conker);
  },
  slug: "conker",
};
