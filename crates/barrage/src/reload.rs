use super::*;

#[derive(Resource)]
pub(crate) struct Reload(pub(crate) Timer);

impl Reload {
  const DELAY: f32 = 0.3;
}

impl Default for Reload {
  fn default() -> Self {
    let mut timer = Timer::from_seconds(Self::DELAY, TimerMode::Once);
    timer.tick(timer.duration());
    Self(timer)
  }
}
