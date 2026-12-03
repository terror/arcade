use super::*;

#[derive(Resource)]
pub struct Rng(u32);

impl Rng {
  #[must_use]
  pub fn new(seed: u32) -> Self {
    Self(seed | 1)
  }

  pub fn roll(&mut self) -> f32 {
    self.0 ^= self.0 << 13;
    self.0 ^= self.0 >> 17;
    self.0 ^= self.0 << 5;

    let [high, low, ..] = self.0.to_be_bytes();

    f32::from(u16::from_be_bytes([high, low])) / 65536.0
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn roll() {
    let mut rng = Rng::new(0);
    assert_eq!([rng.roll(), rng.roll()], [6.103_515_6e-5, 0.015_747_07]);
  }
}
