use {
  self::{
    bellhop::Bellhop, cable::Cable, car::Car, desk::Desk, guest::Guest,
    hotel::Hotel, hud::Hud, kind::Kind, lift::Lift, meter::Meter, place::Place,
    skin::Skin, tally::Tally, transient::Transient,
  },
  bevy::prelude::*,
  engine::{
    Animation, Art, Bitmap, Body, Burst, Controls, Direction, Game, Glide, Ink,
    Label, Lifetime, Outcome, Phase, Readout, Result, Rng, Screen, Shake,
    Status,
  },
  std::collections::HashMap,
};

mod bellhop;
mod cable;
mod car;
mod desk;
mod guest;
mod hotel;
mod hud;
mod kind;
mod lift;
mod meter;
mod place;
mod skin;
mod tally;
mod transient;

pub const GAME: Game = Game {
  controls: &[
    ("W / S", "Up / Down"),
    ("Space", "Express"),
    ("Esc", "Pause"),
  ],
  cover: Hotel::cover,
  description: "Run the only lift in a hotel for monsters. Carry every guest to their floor before they lose patience and storm off.",
  name: "Bellhop",
  plugin: |app| {
    app.add_plugins(Bellhop);
  },
  slug: "bellhop",
};
