use super::*;

pub(crate) struct Pit;

impl Pit {
  pub(crate) const GRID: Grid = Grid {
    columns: 39,
    rows: 25,
    size: 8,
  };

  const HUD: i16 = 112;

  const MOTTO: &str = "EAT. GROW. DON'T CRASH.";

  pub(crate) const START: I16Vec2 = I16Vec2::new(19, 12);

  fn bitmap() -> Bitmap {
    let mut bitmap = Art::arena();

    for top in (28..220).step_by(8) {
      for left in (12..316).step_by(8) {
        bitmap.fill(left, top, 1, 1, Ink::Dusk);
      }
    }

    bitmap
  }

  pub(crate) fn cover() -> Result<Bitmap> {
    let mut cover = Self::bitmap();

    let body = (8..=20)
      .map(|column| (column, 4))
      .chain((5..=7).map(|row| (20, row)));

    for (column, row) in body {
      Self::stamp(&mut cover, &Skin::body(), I16Vec2::new(column, row));
    }

    Self::stamp(&mut cover, &Skin::head()?, I16Vec2::new(20, 8));
    Self::stamp(&mut cover, &Skin::berry()?, I16Vec2::new(27, 8));

    cover.stamp(&Bitmap::text(GAME.name, Ink::Dusk)?.scale(6), 3, 27);
    cover.stamp(&Bitmap::text(GAME.name, Ink::Bone)?.scale(6), 0, 30);

    Ok(cover)
  }

  pub(crate) fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
  ) -> Result<(), BevyError> {
    commands.insert_resource(Skin::new(&mut images)?);

    commands.spawn(Self::bitmap().sprite(&mut images));

    for (title, key, width, ink, x, y) in [
      ("SCORE", "score", 5, Ink::Bone, -Self::HUD, Screen::BAND),
      ("LENGTH", "length", 3, Ink::Mist, Self::HUD, Screen::BAND),
    ] {
      commands.spawn((
        Readout::bundle(title, key, width, ink),
        Transform::from_xyz(x.into(), y.into(), 1.0),
      ));
    }

    commands.spawn((
      Label::new(Self::MOTTO, Ink::Slate, 1),
      Transform::from_xyz(0.0, (-Screen::BAND).into(), 1.0),
    ));

    Ok(())
  }

  fn stamp(cover: &mut Bitmap, bitmap: &Bitmap, cell: I16Vec2) {
    let center = Self::GRID.center(cell);
    cover.stamp(bitmap, center.x, center.y);
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn cover() {
    let cover = Pit::cover().unwrap();
    assert_eq!((cover.width(), cover.height()), (320, 240));
  }
}
