#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum Kind {
  Cactus,
  #[default]
  Flower,
}

impl Kind {
  pub(crate) fn soak(self) -> f32 {
    match self {
      Self::Cactus => 6.0,
      Self::Flower => 4.0,
    }
  }
}
