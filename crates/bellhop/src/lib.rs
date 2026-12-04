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
    Screen, Shake, Sound, Spot, Status,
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
      cue: Cue::Keys(&[Direction::Up]),
      goal: Goal::Changed("goal"),
      spot: "car",
      text: "SEND THE LIFT UP",
    },
    Lesson {
      cue: Cue::Watch,
      goal: Goal::Above("riding", 0),
      spot: "guest",
      text: "STOP AT THE GUEST'S FLOOR",
    },
    Lesson {
      cue: Cue::Watch,
      goal: Goal::Gain("delivered", 1),
      spot: "rider",
      text: "TAKE THEM TO THEIR FLOOR",
    },
    Lesson {
      cue: Cue::CLIMB,
      goal: Goal::Gain("rescued", 1),
      spot: "fretting",
      text: "FETCH THEM BEFORE THEY STORM",
    },
  ],
  name: "Bellhop",
  plugin: |app| {
    app.add_plugins(Bellhop);
  },
  slug: "bellhop",
};
