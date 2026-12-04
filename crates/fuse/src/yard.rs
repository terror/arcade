use super::*;

pub(crate) struct Yard;

impl Yard {
  const CAP: i16 = -99;

  pub(crate) const FUSE: i16 = 90;

  pub(crate) const GRID: Grid = Grid {
    columns: 8,
    rows: 6,
    size: 24,
  };

  const READOUTS: [(&str, &str, usize, Ink, i16); 4] = [
    ("SCORE", "score", 5, Ink::Bone, -120),
    ("CHAIN", "chain", 2, Ink::Lime, -36),
    ("QUOTA", "quota", 2, Ink::Gold, 36),
    ("ROUND", "round", 2, Ink::Mist, 124),
  ];

  pub(crate) const SIZE: (u16, u16) = (192, 144);

  const SKY: Grid = Grid {
    columns: 78,
    rows: 50,
    size: 4,
  };

  const TILE: u16 = 22;

  fn bitmap() -> Bitmap {
    let mut bitmap = Art::frame();

    let mut star = Bitmap::new(1, 1);
    star.fill(0, 0, 1, 1, Ink::Dusk);

    let mut rng = Rng::new(7);

    let cells = Self::SKY.cells().collect::<Vec<I16Vec2>>();

    for _ in 0..70 {
      if let Some(cell) = rng.pick(&cells) {
        let center = Self::SKY.center(cell);
        bitmap.stamp(&star, center.x, center.y);
      }
    }

    let mut tile = Bitmap::new(Self::TILE, Self::TILE);
    tile.fill(1, 0, Self::TILE - 2, Self::TILE, Ink::Void);
    tile.fill(0, 1, Self::TILE, Self::TILE - 2, Ink::Void);

    for cell in Self::GRID.cells() {
      let center = Self::GRID.center(cell);
      bitmap.stamp(&tile, center.x, center.y);
    }

    bitmap.stamp(&Self::cord(Ink::Dusk), 0, Self::FUSE);
    bitmap.stamp(&Art::brick(6, 6, Ink::Gold), Self::CAP, Self::FUSE);

    bitmap
  }

  fn cord(ink: Ink) -> Bitmap {
    let (width, _) = Self::SIZE;

    let mut bitmap = Bitmap::new(width, 2);
    bitmap.fill(0, 0, width, 2, ink);
    bitmap
  }

  pub(crate) fn cover() -> Result<Bitmap> {
    let mut cover = Self::bitmap();

    for (cell, rocket) in &Rack::opening().0 {
      let center = Self::GRID.center(*cell);
      cover.stamp(&Skin::art(*rocket)?, center.x, center.y);
    }

    let center = Self::GRID.center(Cursor::default().0);

    cover.stamp(&Skin::cursor(), center.x, center.y);
    cover.stamp(&Self::cord(Ink::Bone), 0, Self::FUSE);

    let [spark, _] = Skin::spark()?;

    cover.stamp(&spark, Self::GRID.columns * Self::GRID.size / 2, Self::FUSE);

    for index in 0..Spectator::COUNT {
      let [low, high] = Skin::spectator(Self::dress(index))?;
      let home = Spectator::home(index);
      let lift = i16::from(index % 3);

      cover.stamp(if lift == 0 { &low } else { &high }, home.x, home.y + lift);
    }

    cover.stamp(&Bitmap::text(GAME.name, Ink::Dusk)?.scale(6), 3, 9);
    cover.stamp(&Bitmap::text(GAME.name, Ink::Bone)?.scale(6), 0, 12);

    Ok(cover)
  }

  fn dress(index: u8) -> Ink {
    Skin::CROWD[usize::from(index) % Skin::CROWD.len()]
  }

  pub(crate) fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
  ) -> Result<(), BevyError> {
    let skin = Skin::new(&mut images)?;

    let (width, height) = Self::SIZE;

    commands.spawn(Self::bitmap().sprite(&mut images));

    commands.spawn((
      Canvas(Bitmap::new(width, height)),
      Transform::from_xyz(0.0, 0.0, 2.0),
    ));

    commands.spawn((
      Cord,
      Sprite::from_color(Ink::Bone, Vec2::new(Wick::REACH * 2.0, 2.0)),
      Transform::from_xyz(0.0, Self::FUSE.into(), 2.0),
    ));

    let [spark, flash] = Skin::spark()?.map(|frame| images.add(frame.image()));

    commands.spawn((
      Spark,
      Animation::new(vec![spark.clone(), flash], 0.08),
      Sprite::from_image(spark),
      Transform::from_xyz(Wick::REACH, Self::FUSE.into(), 3.0),
    ));

    for name in ["next", "starter"] {
      commands.spawn((Spot(name), Transform::default()));
    }

    for (title, key, width, ink, x) in Self::READOUTS {
      commands.spawn((
        Readout::bundle(title, key, width, ink),
        Transform::from_xyz(x.into(), Screen::BAND.into(), 1.0),
      ));
    }

    for index in 0..Spectator::COUNT {
      let [low, high] = Skin::spectator(Self::dress(index))?
        .map(|frame| images.add(frame.image()));

      let home = Spectator::home(index);

      commands.spawn((
        Spectator {
          phase: f32::from(index) * 0.9,
        },
        Animation::new(
          vec![low.clone(), high],
          0.3 + 0.07 * f32::from(index % 4),
        ),
        Sprite::from_image(low),
        Transform::from_translation(home.as_vec2().extend(2.0)),
      ));
    }

    commands.insert_resource(skin);

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn cover() {
    let cover = Yard::cover().unwrap();
    assert_eq!((cover.width(), cover.height()), (320, 240));
  }

  #[test]
  fn setup() {
    let mut world = World::new();

    world.init_resource::<Assets<Image>>();

    world
      .run_system_once::<_, Result<(), BevyError>, _>(Yard::setup)
      .unwrap()
      .unwrap();

    assert_eq!(
      (
        world.query::<&Canvas>().iter(&world).count(),
        world.query::<&Cord>().iter(&world).count(),
        world.query::<&Readout>().iter(&world).count(),
        world.query::<&Spark>().iter(&world).count(),
        world.query::<&Spectator>().iter(&world).count(),
        world.query::<&Spot>().iter(&world).count(),
        world.contains_resource::<Skin>(),
      ),
      (1, 1, 4, 1, 16, 2, true),
    );
  }
}
