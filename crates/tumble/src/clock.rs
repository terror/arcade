use super::*;

#[derive(Resource)]
pub(crate) struct Clock {
  pub(crate) fall: Timer,
  pub(crate) settle: Timer,
  pub(crate) shift: Timer,
}

impl Clock {
  pub(crate) const DELAY: f32 = 0.2;

  pub(crate) const LOCK: f32 = 0.12;

  pub(crate) const POP: f32 = 0.3;

  pub(crate) const REPEAT: f32 = 0.05;

  pub(crate) const RUSH: f32 = 14.0;

  pub(crate) fn once(seconds: f32) -> Timer {
    Timer::from_seconds(seconds, TimerMode::Once)
  }
}

impl Default for Clock {
  fn default() -> Self {
    Self {
      fall: Timer::new(Round::default().period(), TimerMode::Repeating),
      settle: Self::once(Self::LOCK),
      shift: Self::once(Self::DELAY),
    }
  }
}
