use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Note {
  pub from: f32,
  pub length: f32,
  pub start: f32,
  pub to: f32,
  pub wave: Wave,
}

impl Note {
  #[must_use]
  pub const fn hold(wave: Wave, start: f32, length: f32, pitch: f32) -> Self {
    Self::sweep(wave, start, length, pitch, pitch)
  }

  #[must_use]
  pub const fn sweep(
    wave: Wave,
    start: f32,
    length: f32,
    from: f32,
    to: f32,
  ) -> Self {
    Self {
      from,
      length,
      start,
      to,
      wave,
    }
  }
}
