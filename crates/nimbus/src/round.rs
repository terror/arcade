use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Resource)]
pub(crate) struct Round {
  pub(crate) blooms: u32,
  pub(crate) score: u32,
  pub(crate) streak: u32,
  pub(crate) swap: f32,
  pub(crate) time: f32,
}

impl Round {
  const DRYING: f32 = 2.0;

  const RAMP: f32 = 0.05;

  pub(crate) const SWAP: f32 = 40.0;

  pub(crate) fn drying(self) -> f32 {
    Self::DRYING + Self::RAMP * self.time
  }
}

impl Default for Round {
  fn default() -> Self {
    Self {
      blooms: 0,
      score: 0,
      streak: 0,
      swap: Self::SWAP,
      time: 0.0,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn drying() {
    #[track_caller]
    fn case(time: f32, expected: f32) {
      assert_eq!(Round { time, ..default() }.drying(), expected);
    }

    case(0.0, 2.0);
    case(60.0, 5.0);
  }
}
