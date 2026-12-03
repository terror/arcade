use super::*;

#[derive(Debug, Resource)]
pub(crate) struct Clock(pub(crate) Timer);

impl Default for Clock {
  fn default() -> Self {
    Self(Timer::new(Round::default().limit(), TimerMode::Once))
  }
}
