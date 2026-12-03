use super::*;

#[derive(Debug, PartialEq, Resource)]
pub(crate) struct Clock {
  pub(crate) bloom: Timer,
  pub(crate) growth: Timer,
  pub(crate) snail: Timer,
  pub(crate) verdict: Timer,
}

impl Clock {
  const BLOOM: f32 = 4.0;

  const VERDICT: f32 = 2.0;

  pub(crate) fn new(round: Round) -> Self {
    Self {
      bloom: Timer::from_seconds(Self::BLOOM, TimerMode::Repeating),
      growth: Timer::from_seconds(round.period(), TimerMode::Repeating),
      snail: Timer::from_seconds(round.duration(), TimerMode::Once),
      verdict: Timer::from_seconds(Self::VERDICT, TimerMode::Once),
    }
  }
}

impl Default for Clock {
  fn default() -> Self {
    Self::new(Round::default())
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn new() {
    #[track_caller]
    fn case(number: u8, expected: [f32; 4]) {
      let clock = Clock::new(Round {
        number,
        ..default()
      });

      assert_eq!(
        [clock.bloom, clock.growth, clock.snail, clock.verdict]
          .map(|timer| timer.duration().as_secs_f32()),
        expected,
      );
    }

    case(1, [4.0, 0.6, 15.0, 2.0]);
    case(2, [4.0, 0.56, 18.0, 2.0]);
  }
}
