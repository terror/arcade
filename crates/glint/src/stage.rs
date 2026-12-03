#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) enum Stage {
  Bloom,
  Bud,
  Shoot,
  Sprout,
  Wilt,
}

impl Stage {
  pub(crate) const ALL: [Self; 5] = [
    Self::Bloom,
    Self::Bud,
    Self::Shoot,
    Self::Sprout,
    Self::Wilt,
  ];

  pub(crate) fn sway(self) -> [i16; 2] {
    match self {
      Self::Bloom => [-1, 1],
      Self::Bud | Self::Shoot | Self::Sprout => [0, 1],
      Self::Wilt => [0, 0],
    }
  }
}
