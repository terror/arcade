use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Resource)]
pub(crate) struct Round {
  pub(crate) chain: u32,
  pub(crate) cleared: u32,
  pub(crate) score: u32,
}

impl Round {
  const PACE: f32 = 0.6;

  pub(crate) const POINTS: u32 = 10;

  const QUICKEN: f32 = 0.05;

  const SPRINT: f32 = 0.12;

  const STEP: u32 = 5;

  pub(crate) fn level(self) -> u8 {
    u8::try_from(self.cleared / Self::STEP)
      .unwrap_or(u8::MAX)
      .saturating_add(1)
  }

  pub(crate) fn period(self) -> Duration {
    Duration::from_secs_f32(
      (Self::PACE - Self::QUICKEN * f32::from(self.level() - 1))
        .max(Self::SPRINT),
    )
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn level_and_period() {
    #[track_caller]
    fn case(cleared: u32, expected: (u8, f32)) {
      let round = Round {
        cleared,
        ..default()
      };

      assert_eq!((round.level(), round.period().as_secs_f32()), expected);
    }

    case(0, (1, 0.6));
    case(4, (1, 0.6));
    case(5, (2, 0.55));
    case(9999, (255, 0.12));
  }
}
