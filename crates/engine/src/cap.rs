use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Cap {
  Key(Direction),
  Space,
}

impl Cap {
  pub(crate) fn bitmap(self, lit: bool) -> Result<Bitmap> {
    let (edge, face, glyph) = if lit {
      (Ink::Gold, Ink::Gold, Ink::Void)
    } else {
      (Ink::Slate, Ink::Void, Ink::Bone)
    };

    let text = Bitmap::text(self.label(), glyph)?;

    let (width, height) = (text.width() + 4, text.height() + 4);

    let mut bitmap = Bitmap::new(width, height);

    bitmap.fill(0, 0, width, height, edge);
    bitmap.fill(1, 1, width - 2, height - 2, face);
    bitmap.stamp(&text, 0, 0);

    Ok(bitmap)
  }

  fn label(self) -> &'static str {
    match self {
      Self::Key(Direction::Down) => "S",
      Self::Key(Direction::Left) => "A",
      Self::Key(Direction::Right) => "D",
      Self::Key(Direction::Up) => "W",
      Self::Space => "SPACE",
    }
  }

  pub(crate) fn offset(self) -> Vec2 {
    match self {
      Self::Key(Direction::Down) => Vec2::new(0.0, -6.0),
      Self::Key(Direction::Left) => Vec2::new(-12.0, -6.0),
      Self::Key(Direction::Right) => Vec2::new(12.0, -6.0),
      Self::Key(Direction::Up) => Vec2::new(0.0, 6.0),
      Self::Space => Vec2::ZERO,
    }
  }

  pub(crate) fn pressed(self, controls: &Controls) -> bool {
    match self {
      Self::Key(direction) => {
        controls.axis.dot(direction.vector().as_vec2()) > 0.0
          || controls.step == Some(direction)
          || controls.turn == Some(direction)
      }
      Self::Space => controls.held || controls.tap,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn bitmap() {
    assert_eq!(
      [Cap::Key(Direction::Up), Cap::Space]
        .map(|cap| cap.bitmap(true).unwrap().size()),
      [Vec2::new(9.0, 11.0), Vec2::new(33.0, 11.0)],
    );
  }

  #[test]
  fn pressed() {
    #[track_caller]
    fn case(controls: Controls, expected: [bool; 3]) {
      assert_eq!(
        [
          Cap::Key(Direction::Left),
          Cap::Key(Direction::Up),
          Cap::Space
        ]
        .map(|cap| cap.pressed(&controls)),
        expected,
      );
    }

    case(Controls::default(), [false, false, false]);

    case(
      Controls {
        axis: Vec2::new(-1.0, 0.0),
        ..default()
      },
      [true, false, false],
    );

    case(
      Controls {
        held: true,
        step: Some(Direction::Up),
        ..default()
      },
      [false, true, true],
    );

    case(
      Controls {
        tap: true,
        turn: Some(Direction::Left),
        ..default()
      },
      [true, false, true],
    );
  }
}
