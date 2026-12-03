use super::*;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) enum Tilt {
  Fall,
  Rise,
}

impl Tilt {
  pub(crate) const ALL: [Self; 2] = [Self::Fall, Self::Rise];

  pub(crate) fn bitmap(self) -> Result<Bitmap> {
    let rise = Bitmap::parse(
      "
      ................
      .............44.
      ............b5c.
      ...........b5c..
      ..........b5c...
      .........b5c....
      ........b5c.....
      .......b5c......
      ......b5c.......
      .....b5c........
      ....b5c.........
      ...b5c..........
      ..b5c...........
      .b5c............
      .44.............
      ................
      ",
    )?;

    Ok(match self {
      Self::Fall => {
        let mut fall = Bitmap::new(rise.width(), rise.height());

        for (x, y, ink) in rise.pixels() {
          fall.fill(rise.width() - 1 - x, y, 1, 1, ink);
        }

        fall
      }
      Self::Rise => rise,
    })
  }

  pub(crate) fn flipped(self) -> Self {
    match self {
      Self::Fall => Self::Rise,
      Self::Rise => Self::Fall,
    }
  }

  pub(crate) fn parse(symbol: char) -> Option<Self> {
    match symbol {
      '/' => Some(Self::Rise),
      '\\' => Some(Self::Fall),
      _ => None,
    }
  }

  pub(crate) fn reflect(self, heading: Direction) -> Direction {
    match (self, heading) {
      (Self::Fall, Direction::Left) | (Self::Rise, Direction::Right) => {
        Direction::Up
      }
      (Self::Fall, Direction::Right) | (Self::Rise, Direction::Left) => {
        Direction::Down
      }
      (Self::Fall, Direction::Down) | (Self::Rise, Direction::Up) => {
        Direction::Right
      }
      (Self::Fall, Direction::Up) | (Self::Rise, Direction::Down) => {
        Direction::Left
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn bitmap() {
    assert_eq!(
      Tilt::ALL.map(|tilt| tilt.bitmap().unwrap().pixels().next()),
      [Some((1, 1, Ink::Mist)), Some((13, 1, Ink::Mist))],
    );
  }

  #[test]
  fn parse() {
    assert_eq!(
      ['/', '\\', '.'].map(Tilt::parse),
      [Some(Tilt::Rise), Some(Tilt::Fall), None],
    );
  }

  #[test]
  fn reflect() {
    #[track_caller]
    fn case(tilt: Tilt, expected: [Direction; 4]) {
      assert_eq!(
        (
          Direction::ALL.map(|heading| tilt.reflect(heading)),
          Direction::ALL.map(|heading| tilt.flipped().reflect(heading)),
        ),
        (expected, expected.map(Direction::opposite)),
      );
    }

    case(
      Tilt::Fall,
      [
        Direction::Right,
        Direction::Up,
        Direction::Down,
        Direction::Left,
      ],
    );

    case(
      Tilt::Rise,
      [
        Direction::Left,
        Direction::Down,
        Direction::Up,
        Direction::Right,
      ],
    );
  }
}
