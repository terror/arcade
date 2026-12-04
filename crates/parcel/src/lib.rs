use {
  self::{
    belt::Belt, depot::Depot, flight::Flight, hud::Hud, kind::Kind,
    ledger::Ledger, memo::Memo, order::Order, package::Package, paper::Paper,
    parcel::Parcel, pelican::Pelican, shape::Shape, sign::Sign, signs::Signs,
    skin::Skin, ticker::Ticker, transient::Transient,
  },
  bevy::prelude::*,
  engine::{
    Animation, Art, Bitmap, Burst, Controls, Cue, Direction, Game, Glide, Goal,
    Ink, Label, Lesson, Outcome, Phase, Readout, Result, Rng, Screen, Shake,
    Sound, Spot, Status,
  },
  std::collections::HashMap,
};

mod belt;
mod depot;
mod flight;
mod hud;
mod kind;
mod ledger;
mod memo;
mod order;
mod package;
mod paper;
mod parcel;
mod pelican;
mod shape;
mod sign;
mod signs;
mod skin;
mod ticker;
mod transient;

pub const GAME: Game = Game {
  controls: &[("W A S D", "Fling"), ("Space", "Stamp"), ("Esc", "Pause")],
  cover: Depot::cover,
  description: "A pelican postal clerk flings each parcel down the chute that shows its shape. Management keeps reissuing the signs, so read every memo.",
  lessons: &[
    Lesson {
      cue: Cue::STEER,
      goal: Goal::Gain("sorted", 1),
      spot: "chute",
      text: "FLING PARCELS TO THEIR SHAPE",
    },
    Lesson {
      cue: Cue::Watch,
      goal: Goal::Gain("streak", 3),
      spot: "errors",
      text: "KEEP SORTING WITHOUT ERRORS",
    },
    Lesson {
      cue: Cue::STEER,
      goal: Goal::Gain("sorted", 2),
      spot: "memo",
      text: "MEMO! CHECK THE SIGNS AGAIN",
    },
    Lesson {
      cue: Cue::Tap,
      goal: Goal::Gain("stamps", 1),
      spot: "cracked",
      text: "STAMP CRACKED BOXES FIRST",
    },
  ],
  name: "Parcel",
  plugin: |app| {
    app.add_plugins(Parcel);
  },
  slug: "parcel",
};
