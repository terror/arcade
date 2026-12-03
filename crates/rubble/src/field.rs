use super::*;

pub(crate) struct Field;

impl Field {
  const SCORE: i16 = -112;

  pub(crate) const WIDTH: f32 = 312.0;

  pub(crate) fn cover() -> Result<Bitmap> {
    let mut cover = Art::arena();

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

    commands.spawn(Art::arena().sprite(&mut images));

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

    for (title, key, width, ink, x, y) in [
      ("SCORE", "score", 5, Ink::Bone, Self::SCORE, Screen::BAND),
      ("LEVEL", "level", 2, Ink::Mist, -Self::SCORE, Screen::BAND),
      ("BALLS", "lives", 1, Ink::Slate, 0, -Screen::BAND),
    ] {
      commands.spawn((
        Readout::bundle(title, key, width, ink),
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
