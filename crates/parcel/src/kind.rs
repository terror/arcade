use super::*;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) enum Kind {
  Fragile,
  Plain,
  Ticking,
}

impl Kind {
  pub(crate) fn ink(self) -> Ink {
    match self {
      Self::Fragile => Ink::Bone,
      Self::Plain => Ink::Ember,
      Self::Ticking => Ink::Wine,
    }
  }

  pub(crate) fn points(self) -> u32 {
    match self {
      Self::Fragile | Self::Ticking => 20,
      Self::Plain => 10,
    }
  }
}
