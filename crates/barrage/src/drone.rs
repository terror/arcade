use super::*;

#[derive(Clone, Copy, Component, Debug, PartialEq)]
#[require(Transient)]
pub(crate) struct Drone {
  pub(crate) column: i16,
  pub(crate) row: i16,
}

impl Drone {
  pub(crate) const COLUMNS: i16 = 8;

  const PITCH: I16Vec2 = I16Vec2::new(26, 16);

  pub(crate) const ROWS: i16 = 4;

  pub(crate) const SIZE: Vec2 = Vec2::new(10.0, 8.0);

  const TOP: i16 = 84;

  pub(crate) fn all() -> impl Iterator<Item = Self> {
    (0..Self::ROWS).flat_map(|row| {
      (0..Self::COLUMNS).map(move |column| Self { column, row })
    })
  }

  pub(crate) fn home(self) -> I16Vec2 {
    I16Vec2::new(
      (self.column * 2 + 1 - Self::COLUMNS) * Self::PITCH.x / 2,
      Self::TOP - self.row * Self::PITCH.y,
    )
  }

  pub(crate) fn kind(self) -> Kind {
    Kind::row(self.row)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn all() {
    assert_eq!(Drone::all().count(), 32);
  }

  #[test]
  fn home() {
    #[track_caller]
    fn case(column: i16, row: i16, expected: (i16, i16)) {
      assert_eq!(
        Drone { column, row }.home(),
        I16Vec2::new(expected.0, expected.1),
      );
    }

    case(0, 0, (-91, 84));
    case(4, 1, (13, 68));
    case(7, 3, (91, 36));
  }
}
