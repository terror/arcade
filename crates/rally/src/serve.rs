use super::*;

#[derive(Resource)]
pub(crate) struct Serve {
  pub(crate) side: Side,
  pub(crate) timer: Timer,
}

impl Serve {
  const DELAY: f32 = 0.8;

  pub(crate) fn new(side: Side) -> Self {
    Self {
      side,
      timer: Timer::from_seconds(Self::DELAY, TimerMode::Once),
    }
  }
}
