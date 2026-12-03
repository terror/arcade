#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) enum Lean {
  Left,
  Right,
}

impl Lean {
  pub(crate) const ALL: [Self; 2] = [Self::Left, Self::Right];

  pub(crate) fn flipped(self) -> Self {
    match self {
      Self::Left => Self::Right,
      Self::Right => Self::Left,
    }
  }

  pub(crate) fn shift(self) -> i16 {
    match self {
      Self::Left => -1,
      Self::Right => 1,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn sides() {
    assert_eq!(
      Lean::ALL.map(|lean| (lean.flipped(), lean.shift())),
      [(Lean::Right, -1), (Lean::Left, 1)],
    );
  }
}
