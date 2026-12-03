use super::*;

pub(crate) struct Level;

impl Level {
  const LAYOUTS: [&str; 3] = [
    "
    .............
    6666666666666
    7777777777777
    8888888888888
    9999999999999
    bbbbbbbbbbbbb
    ccccccccccccc
    ",
    "
    ......e......
    .....ede.....
    ....edcde....
    ...edcbcde...
    ..edcb9bcde..
    ...edcbcde...
    ....edcde....
    .....ede.....
    ",
    "
    6.7.8.9.b.c.d
    .6.7.8.9.b.c.
    6.7.8.9.b.c.d
    .6.7.8.9.b.c.
    6.7.8.9.b.c.d
    .6.7.8.9.b.c.
    ",
  ];

  pub(crate) fn advance(
    ball: Single<&mut Ball>,
    bricks: Query<(), With<Brick>>,
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut progress: ResMut<Progress>,
    mut serve: ResMut<Serve>,
  ) -> Result<(), BevyError> {
    if !bricks.is_empty() {
      return Ok(());
    }

    let mut ball = ball.into_inner();

    ball.velocity = Vec2::ZERO;
    progress.level = progress.level.saturating_add(1);
    *serve = Serve::default();

    commands.spawn(Sound::Fanfare);

    Self::spawn(&mut commands, &mut images, progress.level)?;

    Ok(())
  }

  pub(crate) fn bricks(level: u8) -> Result<Vec<(i16, i16, Ink)>> {
    let layout =
      Self::LAYOUTS[usize::from(level.saturating_sub(1)) % Self::LAYOUTS.len()];

    Ok(
      Bitmap::parse(layout)?
        .pixels()
        .map(|(column, row, ink)| {
          let (x, y) = Brick::position(column, row);
          (x, y, ink)
        })
        .collect(),
    )
  }

  pub(crate) fn spawn(
    commands: &mut Commands,
    images: &mut Assets<Image>,
    level: u8,
  ) -> Result {
    let mut handles = HashMap::<Ink, Handle<Image>>::new();

    for (x, y, ink) in Self::bricks(level)? {
      let image = handles
        .entry(ink)
        .or_insert_with(|| images.add(Brick::bitmap(ink).image()))
        .clone();

      commands.spawn((
        Brick,
        Sprite::from_image(image),
        Transform::from_xyz(x.into(), y.into(), 1.0),
      ));
    }

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn advance() {
    #[track_caller]
    fn case(bricks: usize, expected: (u8, usize, Vec<Sound>)) {
      let mut world = World::new();

      world.init_resource::<Assets<Image>>();
      world.init_resource::<Progress>();
      world.init_resource::<Serve>();
      world.spawn(Ball::default());

      for _ in 0..bricks {
        world.spawn(Brick);
      }

      world
        .run_system_once::<_, Result<(), BevyError>, _>(Level::advance)
        .unwrap()
        .unwrap();

      assert_eq!(
        (
          world.resource::<Progress>().level,
          world.query::<&Brick>().iter(&world).count(),
          world
            .query::<&Sound>()
            .iter(&world)
            .copied()
            .collect::<Vec<Sound>>(),
        ),
        expected,
      );
    }

    case(1, (1, 1, Vec::new()));
    case(0, (2, 40, vec![Sound::Fanfare]));
  }

  #[test]
  fn bricks() {
    #[track_caller]
    fn case(level: u8, expected: usize) {
      assert_eq!(Level::bricks(level).unwrap().len(), expected);
    }

    case(1, 78);
    case(2, 40);
    case(3, 39);
    case(4, 78);
  }

  #[test]
  fn layouts_fit_the_field() {
    for layout in Level::LAYOUTS {
      assert_eq!(Bitmap::parse(layout).unwrap().width(), Brick::COLUMNS);
    }
  }
}
