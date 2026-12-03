use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Side {
  Left,
  Right,
}

impl Side {
  pub(crate) fn ink(self) -> Ink {
    match self {
      Self::Left => Ink::Cherry,
      Self::Right => Ink::Aqua,
    }
  }

  pub(crate) fn opposite(self) -> Self {
    match self {
      Self::Left => Self::Right,
      Self::Right => Self::Left,
    }
  }

  pub(crate) fn sign(self) -> f32 {
    match self {
      Self::Left => -1.0,
      Self::Right => 1.0,
    }
  }

  pub(crate) fn verdict(self) -> &'static str {
    match self {
      Self::Left => "YOU WIN",
      Self::Right => "CPU WINS",
    }
  }
}
