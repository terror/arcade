use super::*;

pub(crate) struct Court;

impl Court {
  const BAND: i16 = 112;

  pub(crate) const EDGE: f32 = 100.0;

  const NAME: i16 = 124;

  const TALLY: i16 = 20;

  fn bitmap() -> Bitmap {
    let mut bitmap = Bitmap::new(Screen::WIDTH, Screen::HEIGHT);
    bitmap.fill(0, 0, Screen::WIDTH, Screen::HEIGHT, Ink::Void);
    bitmap.fill(0, 16, Screen::WIDTH, 208, Ink::Slate);
    bitmap.fill(0, 19, Screen::WIDTH, 202, Ink::Mist);
    bitmap.fill(0, 20, Screen::WIDTH, 200, Ink::Night);

    for top in (23..217).step_by(6) {
      bitmap.fill(159, top, 2, 2, Ink::Dusk);
    }

    bitmap
  }

  pub(crate) fn cover() -> Result<Bitmap> {
    let mut cover = Self::bitmap();

    for (side, score, y) in [(Side::Left, "3", 24), (Side::Right, "5", -36)] {
      let sign = match side {
        Side::Left => -1,
        Side::Right => 1,
      };

      cover.stamp(&Paddle::bitmap(side), sign * Paddle::X, y);

      cover.stamp(
        &Bitmap::text(score, side.ink())?.scale(2),
        sign * Self::TALLY,
        Self::BAND,
      );
    }

    cover.stamp(&Ball::bitmap()?, 58, -22);
    cover.stamp(&Bitmap::text(GAME.name, Ink::Dusk)?.scale(6), 3, 27);
    cover.stamp(&Bitmap::text(GAME.name, Ink::Bone)?.scale(6), 0, 30);

    Ok(cover)
  }

  pub(crate) fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
  ) -> Result<(), BevyError> {
    commands.spawn(Sprite::from_image(images.add(Self::bitmap().image())));

    commands.spawn((
      Ball::default(),
      Sprite::from_image(images.add(Ball::bitmap()?.image())),
      Transform::from_xyz(0.0, 0.0, 2.0),
    ));

    for (side, name) in [(Side::Left, "YOU"), (Side::Right, "CPU")] {
      commands.spawn((
        Paddle(side),
        Sprite::from_image(images.add(Paddle::bitmap(side).image())),
        Transform::from_xyz(side.sign() * f32::from(Paddle::X), 0.0, 1.0),
      ));

      commands.spawn((
        Tally(side),
        Label::new("0", side.ink(), 2),
        Transform::from_xyz(
          side.sign() * f32::from(Self::TALLY),
          Self::BAND.into(),
          1.0,
        ),
      ));

      commands.spawn((
        Label::new(name, Ink::Mist, 1),
        Transform::from_xyz(
          side.sign() * f32::from(Self::NAME),
          Self::BAND.into(),
          1.0,
        ),
      ));
    }

    commands.spawn((
      Label::new(format!("FIRST TO {}", Score::TARGET), Ink::Slate, 1),
      Transform::from_xyz(0.0, (-Self::BAND).into(), 1.0),
    ));

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn cover() {
    let cover = Court::cover().unwrap();
    assert_eq!((cover.width(), cover.height()), (320, 240));
  }
}
