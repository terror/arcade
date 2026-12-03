use super::*;

#[derive(Resource)]
pub(crate) struct Clock {
  pub(crate) raid: Timer,
  pub(crate) second: Timer,
  pub(crate) stray: Timer,
}

impl Clock {
  const OPENING: f32 = 3.0;

  const STRAY: f32 = 3.0;

  pub(crate) fn once(seconds: f32) -> Timer {
    Timer::from_seconds(seconds, TimerMode::Once)
  }
}

impl Default for Clock {
  fn default() -> Self {
    Self {
      raid: Self::once(Self::OPENING),
      second: Timer::from_seconds(1.0, TimerMode::Repeating),
      stray: Timer::from_seconds(Self::STRAY, TimerMode::Repeating),
    }
  }
}
