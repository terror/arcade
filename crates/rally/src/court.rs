use super::*;

pub(crate) struct Court;

impl Court {
  const NAME: i16 = 124;

  const TALLY: i16 = 20;

  fn bitmap() -> Bitmap {
    let mut bitmap = Art::frame();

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
        Screen::BAND,
      );
    }

    cover.stamp(&Art::ball()?, 58, -22);
    cover.stamp(&Bitmap::text(GAME.name, Ink::Dusk)?.scale(6), 3, 27);
    cover.stamp(&Bitmap::text(GAME.name, Ink::Bone)?.scale(6), 0, 30);

    Ok(cover)
  }

  pub(crate) fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
  ) -> Result<(), BevyError> {
    commands.spawn(Self::bitmap().sprite(&mut images));

    commands.spawn((
      Ball::default(),
      Art::ball()?.sprite(&mut images),
      Transform::from_xyz(0.0, 0.0, 2.0),
    ));

    for (side, name) in [(Side::Left, "YOU"), (Side::Right, "CPU")] {
      commands.spawn((
        Paddle(side),
        Paddle::bitmap(side).sprite(&mut images),
        Transform::from_xyz(side.sign() * f32::from(Paddle::X), 0.0, 1.0),
      ));

      commands.spawn((
        Tally(side),
        Label::new("0", side.ink(), 2),
        Transform::from_xyz(
          side.sign() * f32::from(Self::TALLY),
          Screen::BAND.into(),
          1.0,
        ),
      ));

      commands.spawn((
        Label::new(name, Ink::Mist, 1),
        Transform::from_xyz(
          side.sign() * f32::from(Self::NAME),
          Screen::BAND.into(),
          1.0,
        ),
      ));
    }

    commands.spawn((
      Label::new(format!("FIRST TO {}", Score::TARGET), Ink::Slate, 1),
      Transform::from_xyz(0.0, (-Screen::BAND).into(), 1.0),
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
