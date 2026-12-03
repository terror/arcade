#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Wave {
  Saw,
  Square,
  Triangle,
}

impl Wave {
  #[must_use]
  pub fn level(self) -> f32 {
    match self {
      Self::Saw | Self::Square => 0.05,
      Self::Triangle => 0.2,
    }
  }
}

#[cfg(target_arch = "wasm32")]
impl From<Wave> for web_sys::OscillatorType {
  fn from(wave: Wave) -> Self {
    match wave {
      Wave::Saw => Self::Sawtooth,
      Wave::Square => Self::Square,
      Wave::Triangle => Self::Triangle,
    }
  }
}
