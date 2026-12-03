use super::*;

#[derive(Resource)]
pub struct Rng(u32);

impl Rng {
  #[must_use]
  pub fn new(seed: u32) -> Self {
    Self(seed | 1)
  }

  pub fn pick<T: Copy>(&mut self, items: &[T]) -> Option<T> {
    let index = usize::try_from(self.step())
      .ok()?
      .checked_rem(items.len())?;

    items.get(index).copied()
  }

  pub fn roll(&mut self) -> f32 {
    let [high, low, ..] = self.step().to_be_bytes();

    f32::from(u16::from_be_bytes([high, low])) / 65536.0
  }

  fn step(&mut self) -> u32 {
    self.0 ^= self.0 << 13;
    self.0 ^= self.0 >> 17;
    self.0 ^= self.0 << 5;
    self.0
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn pick() {
    let mut rng = Rng::new(0);

    assert_eq!(
      [
        rng.pick(&["foo", "bar", "baz"]),
        rng.pick(&["foo", "bar", "baz"]),
        rng.pick::<&str>(&[]),
      ],
      [Some("foo"), Some("bar"), None],
    );
  }

  #[test]
  fn roll() {
    let mut rng = Rng::new(0);
    assert_eq!([rng.roll(), rng.roll()], [6.103_515_6e-5, 0.015_747_07]);
  }
}
