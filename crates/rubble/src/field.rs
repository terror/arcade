use super::*;

pub(crate) struct Field;

impl Field {
  const SCORE: i16 = -112;

  pub(crate) const WIDTH: f32 = 312.0;

  fn bitmap() -> Bitmap {
    let mut bitmap = Art::frame();

    for (wall, trim) in [(0, 3), (317, 316)] {
      bitmap.fill(wall, 16, 3, 208, Ink::Slate);
      bitmap.fill(trim, 19, 1, 202, Ink::Mist);
    }

    bitmap
  }

  pub(crate) fn cover() -> Result<Bitmap> {
    let mut cover = Self::bitmap();

    for (x, y, ink) in Level::bricks(1)? {
      cover.stamp(&Brick::bitmap(ink), x, y);
    }

    cover.stamp(&Paddle::bitmap(), -30, Paddle::Y);
    cover.stamp(&Art::ball()?, 44, -62);
    cover.stamp(&Bitmap::text(GAME.name, Ink::Dusk)?.scale(6), 3, -25);
    cover.stamp(&Bitmap::text(GAME.name, Ink::Bone)?.scale(6), 0, -22);

    Ok(cover)
  }

  pub(crate) fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
  ) -> Result<(), BevyError> {
    let progress = Progress::default();

    commands.spawn(Self::bitmap().sprite(&mut images));

    commands.spawn((
      Ball::default(),
      Art::ball()?.sprite(&mut images),
      Transform::from_translation(Ball::rest(0.0).extend(3.0)),
    ));

    commands.spawn((
      Paddle,
      Paddle::bitmap().sprite(&mut images),
      Transform::from_xyz(0.0, Paddle::Y.into(), 2.0),
    ));

    for (hud, ink, x, y) in [
      (Hud::Score, Ink::Bone, Self::SCORE, Screen::BAND),
      (Hud::Level, Ink::Mist, -Self::SCORE, Screen::BAND),
      (Hud::Lives, Ink::Slate, 0, -Screen::BAND),
    ] {
      commands.spawn((
        hud,
        Label::new(hud.text(progress), ink, 1),
        Transform::from_xyz(x.into(), y.into(), 1.0),
      ));
    }

    Level::spawn(&mut commands, &mut images, progress.level)?;

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn cover() {
    let cover = Field::cover().unwrap();
    assert_eq!((cover.width(), cover.height()), (320, 240));
  }
}
