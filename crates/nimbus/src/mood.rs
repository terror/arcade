use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Mood {
  Calm,
  Smug,
  Worried,
  Wrung,
}

impl Mood {
  const CALM: f32 = 35.0;

  const SMUG: f32 = 70.0;

  pub(crate) fn of(water: f32) -> Self {
    if water >= Self::SMUG {
      Self::Smug
    } else if water >= Self::CALM {
      Self::Calm
    } else if water >= Tank::COST {
      Self::Worried
    } else {
      Self::Wrung
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn of() {
    #[track_caller]
    fn case(water: f32, expected: Mood) {
      assert_eq!(Mood::of(water), expected);
    }

    case(100.0, Mood::Smug);
    case(69.0, Mood::Calm);
    case(34.0, Mood::Worried);
    case(1.0, Mood::Wrung);
  }
}
