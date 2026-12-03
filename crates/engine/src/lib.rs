use {
  self::{blink::Blink, font::Font, overlay::Overlay, paused::Paused},
  bevy::{
    asset::RenderAssetUsages,
    camera::ScalingMode,
    input::InputSystems,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    window::WindowResolution,
  },
  snafu::{Snafu, ensure},
  std::fmt::{self, Display, Formatter},
};

pub use self::{
  bitmap::Bitmap, controls::Controls, engine::Engine, error::Error, game::Game,
  ink::Ink, label::Label, outcome::Outcome, phase::Phase, rng::Rng,
  screen::Screen,
};

mod bitmap;
mod blink;
mod controls;
mod engine;
mod error;
mod font;
mod game;
mod ink;
mod label;
mod outcome;
mod overlay;
mod paused;
mod phase;
mod rng;
mod screen;

pub type Result<T = (), E = Error> = std::result::Result<T, E>;
