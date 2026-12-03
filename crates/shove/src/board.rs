use super::*;

pub(crate) struct Board;

impl Board {
  pub(crate) const GRID: Grid = Grid {
    columns: 9,
    rows: 9,
    size: 20,
  };

  const HUD: i16 = 112;

  const MOTTO: &str = "SHOVE THEM OVERBOARD";

  const SHORE: i16 = 94;

  pub(crate) const SLIDE: f32 = 240.0;

  const WAVES: Grid = Grid {
    columns: 40,
    rows: 25,
    size: 8,
  };

  fn bitmap() -> Bitmap {
    let mut bitmap = Art::frame();

    bitmap.fill(0, 20, Screen::WIDTH, 200, Ink::Dusk);

    let mut wave = Bitmap::new(4, 1);
    wave.fill(0, 0, 4, 1, Ink::Azure);

    let mut rng = Rng::new(7);

    let cells = Self::WAVES.cells().collect::<Vec<I16Vec2>>();

    for _ in 0..60 {
      if let Some(cell) = rng.pick(&cells) {
        let center = Self::WAVES.center(cell);
        bitmap.stamp(&wave, center.x, center.y);
      }
    }

    bitmap
  }

  pub(crate) fn cover() -> Result<Bitmap> {
    let mut cover = Self::bitmap();

    let plank = Plank::bitmap(Plank::SOUND);

    for cell in Self::GRID.cells() {
      let center = Self::GRID.center(cell);
      cover.stamp(&plank, center.x, center.y);
    }

    let [frog, _] = Frog::frames()?;
    let [crab, _] = Kind::Crab.frames()?;
    let [turtle, _] = Kind::Turtle.frames()?;
    let [_, ripple] = Ripple::frames();

    for (bitmap, column, row) in [
      (&ripple, 8, 0),
      (&ripple, 0, 3),
      (&frog, 4, 2),
      (&crab, 5, 2),
      (&turtle, 6, 2),
      (&crab, 7, 2),
      (&crab, 1, 0),
      (&turtle, 2, 7),
      (&crab, 6, 8),
    ] {
      let center = Self::GRID.center(I16Vec2::new(column, row));
      cover.stamp(bitmap, center.x, center.y);
    }

    cover.stamp(&Bitmap::text(GAME.name, Ink::Wine)?.scale(6), 3, 27);
    cover.stamp(&Bitmap::text(GAME.name, Ink::Bone)?.scale(6), 0, 30);

    Ok(cover)
  }

  pub(crate) fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
  ) -> Result<(), BevyError> {
    let skin = Skin::new(&mut images)?;

    commands.spawn(Self::bitmap().sprite(&mut images));

    Plank::spawn(&mut commands, &skin);

    let home = Self::spot(Raft::default().frog);

    commands.spawn((
      Frog,
      Sprite::from_image(skin.frog[0].clone()),
      Animation::new(skin.frog.to_vec(), Frog::BOB),
      Glide {
        speed: Self::SLIDE,
        target: home,
      },
      Transform::from_translation(home.extend(Frog::LAYER)),
    ));

    for (title, key, width, ink, x) in [
      ("SCORE", "score", 5, Ink::Bone, -Self::HUD),
      ("SPLASHED", "splashed", 3, Ink::Mist, Self::HUD),
    ] {
      commands.spawn((
        Readout::bundle(title, key, width, ink),
        Transform::from_xyz(x.into(), Screen::BAND.into(), 1.0),
      ));
    }

    commands.spawn((
      Label::new(Self::MOTTO, Ink::Slate, 1),
      Transform::from_xyz(0.0, (-Screen::BAND).into(), 1.0),
    ));

    commands.insert_resource(skin);

    Ok(())
  }

  pub(crate) fn spot(cell: I16Vec2) -> Vec2 {
    Self::GRID
      .center(cell)
      .clamp(I16Vec2::splat(-Self::SHORE), I16Vec2::splat(Self::SHORE))
      .as_vec2()
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn cover() {
    let cover = Board::cover().unwrap();
    assert_eq!((cover.width(), cover.height()), (320, 240));
  }

  #[test]
  fn setup() {
    let mut world = World::new();

    world.init_resource::<Assets<Image>>();

    world
      .run_system_once::<_, Result<(), BevyError>, _>(Board::setup)
      .unwrap()
      .unwrap();

    assert_eq!(
      (
        world.query::<&Plank>().iter(&world).count(),
        world.query::<&Frog>().iter(&world).count(),
        world.query::<&Readout>().iter(&world).count(),
        world.contains_resource::<Skin>(),
      ),
      (81, 1, 2, true),
    );
  }

  #[test]
  fn spot() {
    #[track_caller]
    fn case(column: i16, row: i16, expected: (f32, f32)) {
      assert_eq!(
        Board::spot(I16Vec2::new(column, row)),
        Vec2::new(expected.0, expected.1),
      );
    }

    case(4, 4, (0.0, 0.0));
    case(0, 8, (-80.0, 80.0));
    case(9, -1, (94.0, -94.0));
  }
}
