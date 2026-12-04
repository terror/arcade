use super::*;

#[derive(Clone, Copy, Component, Debug, PartialEq)]
#[require(Transient)]
pub(crate) struct Package {
  pub(crate) kind: Kind,
  pub(crate) shape: Shape,
  pub(crate) slot: u8,
  pub(crate) stamped: bool,
}

impl Package {
  const LAYER: f32 = 3.0;

  const TICK: f32 = 0.3;

  pub(crate) fn bundle(self, skin: &Skin, position: Vec2) -> impl Bundle {
    (
      self,
      self.look(skin),
      Glide {
        speed: Belt::SPEED,
        target: position,
      },
      Transform::from_translation(position.extend(Self::LAYER)),
    )
  }

  pub(crate) fn cracked(self, position: Vec2) -> bool {
    self.kind == Kind::Fragile && !self.stamped && self.held(position)
  }

  pub(crate) fn goal(self, signs: Signs) -> Option<Direction> {
    let chute = signs.chute(self.shape)?;

    Some(if self.kind == Kind::Ticking {
      chute.opposite()
    } else {
      chute
    })
  }

  pub(crate) fn held(self, position: Vec2) -> bool {
    self.slot == 0 && position.x >= Belt::END.x
  }

  pub(crate) fn look(self, skin: &Skin) -> impl Bundle {
    let frames = skin.frames(self);

    (
      Sprite::from_image(frames.first().cloned().unwrap_or_default()),
      Animation::new(frames, Self::TICK),
    )
  }

  pub(crate) fn passes(self, turn: Direction, signs: Signs) -> bool {
    (self.kind != Kind::Fragile || self.stamped)
      && self.goal(signs) == Some(turn)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn cracked() {
    #[track_caller]
    fn case(kind: Kind, stamped: bool, x: f32, expected: bool) {
      let package = Package {
        kind,
        shape: Shape::Circle,
        slot: 0,
        stamped,
      };

      assert_eq!(package.cracked(Vec2::new(x, 0.0)), expected);
    }

    case(Kind::Fragile, false, 0.0, true);
    case(Kind::Fragile, false, -37.0, false);
    case(Kind::Fragile, true, 0.0, false);
    case(Kind::Plain, false, 0.0, false);
  }

  #[test]
  fn held() {
    #[track_caller]
    fn case(slot: u8, x: f32, expected: bool) {
      let package = Package {
        kind: Kind::Plain,
        shape: Shape::Circle,
        slot,
        stamped: false,
      };

      assert_eq!(package.held(Vec2::new(x, 0.0)), expected);
    }

    case(0, -37.0, false);
    case(0, -36.0, true);
    case(0, 0.0, true);
    case(1, -36.0, false);
  }

  #[test]
  fn passes() {
    #[track_caller]
    fn case(
      kind: Kind,
      stamped: bool,
      turn: Direction,
      expected: (Option<Direction>, bool),
    ) {
      let package = Package {
        kind,
        shape: Shape::Square,
        slot: 0,
        stamped,
      };

      let signs = Signs::default();

      assert_eq!((package.goal(signs), package.passes(turn, signs)), expected);
    }

    let (left, right) = (Direction::Left, Direction::Right);

    case(Kind::Plain, false, right, (Some(right), true));
    case(Kind::Plain, false, left, (Some(right), false));
    case(Kind::Fragile, false, right, (Some(right), false));
    case(Kind::Fragile, true, right, (Some(right), true));
    case(Kind::Fragile, true, left, (Some(right), false));
    case(Kind::Ticking, false, left, (Some(left), true));
    case(Kind::Ticking, false, right, (Some(left), false));
  }
}
