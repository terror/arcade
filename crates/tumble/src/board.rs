use super::*;

pub(crate) struct Board;

impl Board {
  pub(crate) const GRID: Grid = Grid {
    columns: 8,
    rows: 16,
    size: 12,
  };

  const HUD: i16 = 112;

  const MOTTO: &str = "LINK FOUR TO POP";

  pub(crate) const PREVIEW: I16Vec2 = I16Vec2::new(104, 40);

  fn bitmap() -> Bitmap {
    let mut bitmap = Art::frame();

    for (left, top, width, height) in [(110, 22, 100, 196), (238, 54, 52, 52)] {
      bitmap.fill(left, top, width, height, Ink::Slate);
      bitmap.fill(left + 1, top + 1, width - 2, height - 2, Ink::Mist);
      bitmap.fill(left + 2, top + 2, width - 4, height - 4, Ink::Void);
    }

    for top in (36..216).step_by(12) {
      for left in (124..208).step_by(12) {
        bitmap.fill(left, top, 1, 1, Ink::Night);
      }
    }

    bitmap
  }

  pub(crate) fn cover() -> Result<Bitmap> {
    let mut cover = Self::bitmap();

    let stack = ["g.......", "gc...a..", "ccl.laa.", "gclllagg"];

    for (line, row) in stack.iter().rev().zip(0..) {
      for (character, column) in line.chars().zip(0..) {
        let ink = match character {
          'a' => Ink::Aqua,
          'c' => Ink::Cherry,
          'g' => Ink::Gold,
          'l' => Ink::Lime,
          _ => continue,
        };

        Self::stamp(
          &mut cover,
          ink,
          Self::GRID.center(I16Vec2::new(column, row)),
        );
      }
    }

    for (offset, ink) in [(0, Ink::Violet), (1, Ink::Aqua), (2, Ink::Aqua)] {
      Self::stamp(
        &mut cover,
        ink,
        Self::GRID.center(I16Vec2::new(5, 12 + offset)),
      );

      Self::stamp(
        &mut cover,
        Piece::INKS[usize::from(offset.unsigned_abs())],
        Self::PREVIEW + I16Vec2::new(0, (offset - 1) * Self::GRID.size),
      );
    }

    cover.stamp(&Bitmap::text(GAME.name, Ink::Dusk)?.scale(6), 3, 7);
    cover.stamp(&Bitmap::text(GAME.name, Ink::Bone)?.scale(6), 0, 10);

    Ok(cover)
  }

  pub(crate) fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
  ) {
    commands.insert_resource(Skin::new(&mut images));

    commands.spawn(Self::bitmap().sprite(&mut images));

    for (title, key, width, ink, x, y) in [
      ("SCORE", "score", 5, Ink::Bone, -Self::HUD, Screen::BAND),
      ("LEVEL", "level", 2, Ink::Mist, Self::HUD, Screen::BAND),
    ] {
      commands.spawn((
        Readout::bundle(title, key, width, ink),
        Transform::from_xyz(x.into(), y.into(), 1.0),
      ));
    }

    commands.spawn((
      Label::new("NEXT", Ink::Mist, 1),
      Transform::from_xyz(
        Self::PREVIEW.x.into(),
        f32::from(Self::PREVIEW.y) + 36.0,
        1.0,
      ),
    ));

    commands.spawn((
      Label::new(Self::MOTTO, Ink::Slate, 1),
      Transform::from_xyz(0.0, (-Screen::BAND).into(), 1.0),
    ));
  }

  fn stamp(cover: &mut Bitmap, ink: Ink, center: I16Vec2) {
    cover.stamp(&Skin::bitmap(ink), center.x, center.y);
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn cover() {
    let cover = Board::cover().unwrap();
    assert_eq!((cover.width(), cover.height()), (320, 240));
  }
}
