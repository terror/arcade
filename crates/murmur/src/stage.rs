use super::*;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum Stage {
  #[default]
  Day,
  Dusk,
  Night,
}

impl Stage {
  pub(crate) const LENGTH: u64 = 50;

  pub(crate) fn at(elapsed: Duration) -> Self {
    match elapsed.as_secs() / Self::LENGTH {
      0 => Self::Day,
      1 => Self::Dusk,
      _ => Self::Night,
    }
  }

  pub(crate) fn inks(self) -> [Ink; 3] {
    match self {
      Self::Day => [Ink::Azure, Ink::Aqua, Ink::Jade],
      Self::Dusk => [Ink::Violet, Ink::Orchid, Ink::Night],
      Self::Night => [Ink::Dusk, Ink::Slate, Ink::Void],
    }
  }

  pub(crate) fn interval(self) -> f32 {
    match self {
      Self::Day => 5.0,
      Self::Dusk => 4.0,
      Self::Night => 3.2,
    }
  }

  pub(crate) fn lead(self) -> f32 {
    match self {
      Self::Day => 0.5,
      Self::Dusk => 0.75,
      Self::Night => 1.0,
    }
  }

  pub(crate) fn number(self) -> u8 {
    match self {
      Self::Day => 1,
      Self::Dusk => 2,
      Self::Night => 3,
    }
  }

  pub(crate) fn pair(self, sortie: u32) -> bool {
    match self {
      Self::Day => false,
      Self::Dusk => sortie.is_multiple_of(2),
      Self::Night => true,
    }
  }

  pub(crate) fn speed(self) -> f32 {
    match self {
      Self::Day => 190.0,
      Self::Dusk => 230.0,
      Self::Night => 270.0,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn escalation() {
    #[track_caller]
    fn case(
      elapsed: u64,
      expected: (Stage, [Ink; 3], f32, f32, u8, [bool; 2], f32),
    ) {
      let stage = Stage::at(Duration::from_secs(elapsed));

      assert_eq!(
        (
          stage,
          stage.inks(),
          stage.interval(),
          stage.lead(),
          stage.number(),
          [stage.pair(2), stage.pair(3)],
          stage.speed(),
        ),
        expected,
      );
    }

    case(
      49,
      (
        Stage::Day,
        [Ink::Azure, Ink::Aqua, Ink::Jade],
        5.0,
        0.5,
        1,
        [false, false],
        190.0,
      ),
    );

    case(
      50,
      (
        Stage::Dusk,
        [Ink::Violet, Ink::Orchid, Ink::Night],
        4.0,
        0.75,
        2,
        [true, false],
        230.0,
      ),
    );

    case(
      900,
      (
        Stage::Night,
        [Ink::Dusk, Ink::Slate, Ink::Void],
        3.2,
        1.0,
        3,
        [true, true],
        270.0,
      ),
    );
  }
}
