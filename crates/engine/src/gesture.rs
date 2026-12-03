use super::*;

#[derive(Debug, Default, PartialEq)]
pub(crate) struct Gesture {
  anchor: Option<Vec2>,
  swiped: bool,
}

impl Gesture {
  pub(crate) fn update(
    &mut self,
    pointer: Option<Vec2>,
  ) -> (Option<Direction>, bool) {
    let swipe = pointer
      .zip(self.anchor)
      .and_then(|(current, start)| Direction::swipe(current - start));

    let tap = pointer.is_none() && self.anchor.is_some() && !self.swiped;

    self.swiped = pointer.is_some() && (self.swiped || swipe.is_some());

    self.anchor = if swipe.is_some() {
      pointer
    } else {
      pointer.and(self.anchor.or(pointer))
    };

    (swipe, tap)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn update() {
    #[track_caller]
    fn case(
      gesture: &mut Gesture,
      pointer: Option<(f32, f32)>,
      expected: (Option<Direction>, bool),
    ) {
      assert_eq!(
        gesture.update(pointer.map(|(x, y)| Vec2::new(x, y))),
        expected,
      );
    }

    let mut gesture = Gesture::default();

    case(&mut gesture, None, (None, false));
    case(&mut gesture, Some((0.0, 0.0)), (None, false));
    case(&mut gesture, Some((5.0, 0.0)), (None, false));
    case(&mut gesture, None, (None, true));
    case(&mut gesture, Some((0.0, 0.0)), (None, false));
    case(
      &mut gesture,
      Some((20.0, 0.0)),
      (Some(Direction::Right), false),
    );
    case(&mut gesture, Some((25.0, 0.0)), (None, false));
    case(
      &mut gesture,
      Some((25.0, 14.0)),
      (Some(Direction::Up), false),
    );
    case(&mut gesture, None, (None, false));

    assert_eq!(gesture, Gesture::default());
  }
}
