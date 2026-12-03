use super::*;

#[derive(Component)]
pub(crate) struct Reticle;

impl Reticle {
  const ARM: u16 = 6;

  pub(crate) const PULSE: f32 = 0.4;

  const SIZE: u16 = 24;

  const WEIGHT: u16 = 2;

  fn bitmap(inset: u16, ink: Ink) -> Bitmap {
    let mut bitmap = Bitmap::new(Self::SIZE, Self::SIZE);

    let near = inset;

    let far = Self::SIZE - inset;

    for (left, top) in [
      (near, near),
      (far - Self::ARM, near),
      (near, far - Self::WEIGHT),
      (far - Self::ARM, far - Self::WEIGHT),
    ] {
      bitmap.fill(left, top, Self::ARM, Self::WEIGHT, ink);
    }

    for (left, top) in [
      (near, near),
      (far - Self::WEIGHT, near),
      (near, far - Self::ARM),
      (far - Self::WEIGHT, far - Self::ARM),
    ] {
      bitmap.fill(left, top, Self::WEIGHT, Self::ARM, ink);
    }

    bitmap
  }

  pub(crate) fn frames() -> [Bitmap; 2] {
    [Self::bitmap(0, Ink::Bone), Self::bitmap(1, Ink::Gold)]
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn frames() {
    assert_eq!(
      Reticle::frames().map(|frame| {
        (frame.size(), frame.pixels().next(), frame.pixels().count())
      }),
      [
        (Vec2::splat(24.0), Some((0, 0, Ink::Bone)), 80),
        (Vec2::splat(24.0), Some((1, 1, Ink::Gold)), 80),
      ],
    );
  }
}
