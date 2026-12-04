use {
  self::{
    blink::Blink, cap::Cap, card::Card, coach::Coach, font::Font,
    gesture::Gesture, keycap::Keycap, overlay::Overlay, paused::Paused,
    pointer::Pointer, repeat::Repeat, speaker::Speaker, stage::Stage,
  },
  bevy::{
    asset::RenderAssetUsages,
    camera::ScalingMode,
    input::InputSystems,
    math::I16Vec2,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    window::WindowResolution,
  },
  snafu::{Snafu, ensure},
  std::{
    collections::{BTreeMap, BTreeSet},
    f32::consts::TAU,
    fmt::{self, Display, Formatter},
    time::Duration,
  },
};

pub use self::{
  animation::Animation, art::Art, bitmap::Bitmap, body::Body, burst::Burst,
  canvas::Canvas, controls::Controls, cue::Cue, direction::Direction,
  engine::Engine, error::Error, game::Game, glide::Glide, goal::Goal,
  grid::Grid, ink::Ink, label::Label, lesson::Lesson, lifetime::Lifetime,
  motion::Motion, note::Note, outcome::Outcome, phase::Phase, readout::Readout,
  rng::Rng, save::Save, screen::Screen, shake::Shake, sound::Sound, spot::Spot,
  status::Status, wave::Wave,
};

mod animation;
mod art;
mod bitmap;
mod blink;
mod body;
mod burst;
mod canvas;
mod cap;
mod card;
mod coach;
mod controls;
mod cue;
mod direction;
mod engine;
mod error;
mod font;
mod game;
mod gesture;
mod glide;
mod goal;
mod grid;
mod ink;
mod keycap;
mod label;
mod lesson;
mod lifetime;
mod motion;
mod note;
mod outcome;
mod overlay;
mod paused;
mod phase;
mod pointer;
mod readout;
mod repeat;
mod rng;
mod save;
mod screen;
mod shake;
mod sound;
mod speaker;
mod spot;
mod stage;
mod status;
mod wave;

pub type Result<T = (), E = Error> = std::result::Result<T, E>;

#[must_use]
pub fn approach(current: f32, target: f32, step: f32, limit: f32) -> f32 {
  (current + (target - current).clamp(-step, step)).clamp(-limit, limit)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn approach_target() {
    #[track_caller]
    fn case(current: f32, target: f32, expected: f32) {
      assert_eq!(approach(current, target, 2.0, 86.0), expected);
    }

    case(0.0, 10.0, 2.0);
    case(0.0, -10.0, -2.0);
    case(0.0, 1.0, 1.0);
    case(85.0, 200.0, 86.0);
    case(-85.0, -200.0, -86.0);
  }
}
