use super::*;

#[derive(Resource)]
pub(crate) struct Pulse(pub(crate) Timer);

impl Default for Pulse {
  fn default() -> Self {
    Self(Timer::new(Snake::default().pace(), TimerMode::Repeating))
  }
}
