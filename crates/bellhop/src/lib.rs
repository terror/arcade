use {
  self::{
    bellhop::Bellhop, cable::Cable, car::Car, desk::Desk, guest::Guest,
    hotel::Hotel, hud::Hud, kind::Kind, lift::Lift, meter::Meter, place::Place,
    skin::Skin, tally::Tally, transient::Transient,
  },
  bevy::prelude::*,
  engine::{
    Animation, Art, Bitmap, Body, Burst, Controls, Cue, Direction, Game, Glide,
    Goal, Ink, Label, Lesson, Lifetime, Outcome, Phase, Readout, Result, Rng,
    Screen, Shake, Sound, Status,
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
  lessons: &[
    Lesson {
      cue: Cue::CLIMB,
      goal: Goal::Changed("goal"),
      spot: "",
      text: "SEND THE LIFT UP OR DOWN",
    },
    Lesson {
      cue: Cue::Watch,
      goal: Goal::Above("riding", 0),
      spot: "",
      text: "STOP AT A FLOOR FOR A GUEST",
    },
    Lesson {
      cue: Cue::Watch,
      goal: Goal::Gain("delivered", 1),
      spot: "",
      text: "TAKE THEM TO THEIR FLOOR",
    },
  ],
  name: "Bellhop",
  plugin: |app| {
    app.add_plugins(Bellhop);
  },
  slug: "bellhop",
};
