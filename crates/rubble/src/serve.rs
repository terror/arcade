use super::*;

#[derive(Resource)]
pub(crate) struct Serve(pub(crate) Timer);

impl Serve {
  const DELAY: f32 = 0.8;
}

impl Default for Serve {
  fn default() -> Self {
    Self(Timer::from_seconds(Self::DELAY, TimerMode::Once))
  }
}
