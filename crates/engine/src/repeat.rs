use super::*;

#[derive(Debug, Default)]
pub(crate) struct Repeat {
  pub(crate) direction: Option<Direction>,
  timer: Timer,
}

impl Repeat {
  const DELAY: f32 = 0.25;

  const PERIOD: f32 = 0.08;

  pub(crate) fn update(
    &mut self,
    held: Option<Direction>,
    delta: Duration,
  ) -> Option<Direction> {
    if held != self.direction {
      self.direction = held;
      self.timer = Timer::from_seconds(Self::DELAY, TimerMode::Once);
      return held;
    }

    if held.is_some() && self.timer.tick(delta).is_finished() {
      self.timer = Timer::from_seconds(Self::PERIOD, TimerMode::Once);
      return held;
    }

    None
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn update() {
    let mut repeat = Repeat::default();

    let mut update = |held, milliseconds| {
      repeat.update(held, Duration::from_millis(milliseconds))
    };

    assert_eq!(
      [
        update(Some(Direction::Left), 0),
        update(Some(Direction::Left), 100),
        update(Some(Direction::Left), 200),
        update(Some(Direction::Left), 50),
        update(Some(Direction::Left), 50),
        update(Some(Direction::Up), 0),
        update(None, 500),
        update(None, 500),
      ],
      [
        Some(Direction::Left),
        None,
        Some(Direction::Left),
        None,
        Some(Direction::Left),
        Some(Direction::Up),
        None,
        None,
      ],
    );
  }
}
