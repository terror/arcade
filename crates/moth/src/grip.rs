#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum Grip {
  Held,
  Open,
  #[default]
  Stale,
}

impl Grip {
  pub(crate) fn next(self, held: bool, tap: bool) -> Self {
    match (self, held, tap) {
      (_, false, _) => Self::Open,
      (Self::Stale, true, false) => Self::Stale,
      (_, true, _) => Self::Held,
    }
  }

  pub(crate) fn released(self, held: bool, tap: bool) -> bool {
    !held && (tap || self == Self::Held)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn transitions() {
    #[track_caller]
    fn case(grip: Grip, held: bool, tap: bool, expected: (Grip, bool)) {
      assert_eq!((grip.next(held, tap), grip.released(held, tap)), expected,);
    }

    case(Grip::Stale, true, false, (Grip::Stale, false));
    case(Grip::Stale, false, false, (Grip::Open, false));
    case(Grip::Stale, true, true, (Grip::Held, false));
    case(Grip::Open, false, false, (Grip::Open, false));
    case(Grip::Open, true, false, (Grip::Held, false));
    case(Grip::Open, false, true, (Grip::Open, true));
    case(Grip::Held, true, false, (Grip::Held, false));
    case(Grip::Held, false, false, (Grip::Open, true));
  }
}
