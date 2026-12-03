use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Direction {
  Down,
  Left,
  Right,
  Up,
}

impl Direction {
  pub const ALL: [Self; 4] = [Self::Down, Self::Left, Self::Right, Self::Up];

  const SWIPE: f32 = 12.0;

  pub(crate) fn drag(
    anchor: &mut Option<Vec2>,
    pointer: Option<Vec2>,
  ) -> Option<Self> {
    let swipe = pointer
      .zip(*anchor)
      .and_then(|(current, start)| Self::swipe(current - start));

    *anchor = if swipe.is_some() {
      pointer
    } else {
      pointer.and(anchor.or(pointer))
    };

    swipe
  }

  pub(crate) fn keys(self) -> [KeyCode; 2] {
    match self {
      Self::Down => [KeyCode::KeyS, KeyCode::ArrowDown],
      Self::Left => [KeyCode::KeyA, KeyCode::ArrowLeft],
      Self::Right => [KeyCode::KeyD, KeyCode::ArrowRight],
      Self::Up => [KeyCode::KeyW, KeyCode::ArrowUp],
    }
  }

  #[must_use]
  pub fn opposite(self) -> Self {
    match self {
      Self::Down => Self::Up,
      Self::Left => Self::Right,
      Self::Right => Self::Left,
      Self::Up => Self::Down,
    }
  }

  fn swipe(delta: Vec2) -> Option<Self> {
    if delta.abs().max_element() < Self::SWIPE {
      return None;
    }

    let direction = if delta.x.abs() > delta.y.abs() {
      if delta.x > 0.0 {
        Self::Right
      } else {
        Self::Left
      }
    } else if delta.y > 0.0 {
      Self::Up
    } else {
      Self::Down
    };

    Some(direction)
  }

  #[must_use]
  pub fn vector(self) -> I16Vec2 {
    match self {
      Self::Down => I16Vec2::new(0, -1),
      Self::Left => I16Vec2::new(-1, 0),
      Self::Right => I16Vec2::new(1, 0),
      Self::Up => I16Vec2::new(0, 1),
    }
  }
}

impl Display for Direction {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    write!(f, "{}", format!("{self:?}").to_lowercase())
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn display() {
    assert_eq!(Direction::Up.to_string(), "up");
  }

  #[test]
  fn drag() {
    #[track_caller]
    fn case(
      anchor: &mut Option<Vec2>,
      pointer: Option<Vec2>,
      expected: (Option<Direction>, Option<Vec2>),
    ) {
      assert_eq!((Direction::drag(anchor, pointer), *anchor), expected);
    }

    let mut anchor = None;

    case(&mut anchor, None, (None, None));
    case(&mut anchor, Some(Vec2::ZERO), (None, Some(Vec2::ZERO)));
    case(
      &mut anchor,
      Some(Vec2::new(5.0, 0.0)),
      (None, Some(Vec2::ZERO)),
    );

    case(
      &mut anchor,
      Some(Vec2::new(20.0, 0.0)),
      (Some(Direction::Right), Some(Vec2::new(20.0, 0.0))),
    );

    case(&mut anchor, None, (None, None));
  }

  #[test]
  fn swipe() {
    #[track_caller]
    fn case(x: f32, y: f32, expected: Option<Direction>) {
      assert_eq!(Direction::swipe(Vec2::new(x, y)), expected);
    }

    case(11.0, -11.0, None);
    case(12.0, 0.0, Some(Direction::Right));
    case(-12.0, 5.0, Some(Direction::Left));
    case(5.0, 12.0, Some(Direction::Up));
    case(5.0, -12.0, Some(Direction::Down));
  }

  #[test]
  fn vectors_oppose() {
    for direction in Direction::ALL {
      assert_eq!(
        direction.vector() + direction.opposite().vector(),
        I16Vec2::ZERO,
      );
    }
  }
}
