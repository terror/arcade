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
      Spot("ball"),
      Art::ball()?.sprite(&mut images),
      Transform::from_xyz(0.0, 0.0, 2.0),
    ));

    for (side, name, spot) in [
      (Side::Left, "YOU", "paddle"),
      (Side::Right, "CPU", "machine"),
    ] {
      commands.spawn((
        Paddle(side),
        Spot(spot),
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
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn cover() {
    let cover = Court::cover().unwrap();
    assert_eq!((cover.width(), cover.height()), (320, 240));
  }

  #[test]
  fn setup() {
    let mut world = World::new();

    world.init_resource::<Assets<Image>>();

    world
      .run_system_once::<_, Result<(), BevyError>, _>(Court::setup)
      .unwrap()
      .unwrap();

    let mut spots = world
      .query::<(&Spot, &Transform)>()
      .iter(&world)
      .map(|(spot, transform)| (spot.0, transform.translation.x))
      .collect::<Vec<(&str, f32)>>();

    spots.sort_by(|a, b| a.0.cmp(b.0));

    assert_eq!(
      spots,
      [("ball", 0.0), ("machine", 144.0), ("paddle", -144.0)],
    );
  }
}
