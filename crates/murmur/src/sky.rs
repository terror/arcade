use super::*;

#[derive(Component)]
pub(crate) struct Sky(Stage);

impl Sky {
  const CLOUDS: [(u16, u16); 3] = [(34, 30), (150, 58), (236, 84)];

  const HEIGHT: u16 = 200;

  const HILLS: [(i16, i16, i16); 4] = [
    (-120, 50, -86),
    (-20, 70, -90),
    (70, 40, -84),
    (150, 46, -88),
  ];

  const HUD: i16 = 112;

  const STARS: u8 = 48;

  const TREES: [i16; 3] = [-70, 30, 118];

  fn bitmap(stage: Stage) -> Bitmap {
    let [high, low, ground] = stage.inks();

    let mut sky = Bitmap::new(Screen::WIDTH, Self::HEIGHT);

    sky.fill(0, 0, Screen::WIDTH, Self::HEIGHT, high);

    for (top, height) in [(118, 1), (124, 2), (131, 3), (139, 61)] {
      sky.fill(0, top, Screen::WIDTH, height, low);
    }

    match stage {
      Stage::Day => {
        sky.disc(I16Vec2::new(112, 62), 10, Ink::Gold);
        sky.disc(I16Vec2::new(112, 62), 6, Ink::Bone);
        Self::clouds(&mut sky, Ink::Aqua);
      }
      Stage::Dusk => {
        sky.disc(I16Vec2::new(100, -88), 14, Ink::Ember);
        sky.disc(I16Vec2::new(100, -88), 9, Ink::Gold);
        Self::clouds(&mut sky, Ink::Wine);
      }
      Stage::Night => {
        let mut rng = Rng::new(7);

        let columns = (-156..=156).step_by(6).collect::<Vec<i16>>();

        let rows = (-8..=96).step_by(4).collect::<Vec<i16>>();

        for _ in 0..Self::STARS {
          if let Some(star) = rng.pick(&columns).zip(rng.pick(&rows)) {
            sky.plot(star.into(), Ink::Mist);
          }
        }

        sky.disc(I16Vec2::new(112, 62), 9, Ink::Bone);
        sky.disc(I16Vec2::new(116, 65), 8, high);
      }
    }

    sky.fill(0, 195, Screen::WIDTH, 5, ground);

    for (x, radius, top) in Self::HILLS {
      sky.disc(I16Vec2::new(x, top - radius), radius, ground);
    }

    for x in Self::TREES {
      for trunk in [x, x + 1] {
        sky.line(I16Vec2::new(trunk, -95), I16Vec2::new(trunk, -80), ground);
      }

      sky.disc(I16Vec2::new(x, -76), 5, ground);
      sky.disc(I16Vec2::new(x + 4, -80), 3, ground);
    }

    let mut bitmap = Art::frame();

    bitmap.stamp(&sky, 0, 0);

    bitmap
  }

  fn clouds(sky: &mut Bitmap, ink: Ink) {
    for (left, top) in Self::CLOUDS {
      sky.fill(left, top, 28, 4, ink);
      sky.fill(left + 6, top - 3, 14, 3, ink);
    }
  }

  pub(crate) fn cover() -> Result<Bitmap> {
    let mut cover = Self::bitmap(Stage::Dusk);

    let [hawk, _] = Skin::hawk()?;

    let [leader, _] = Skin::leader()?;

    let [starling, _] = Skin::starling()?;

    let [stray, _] = Skin::stray()?;

    let starling = starling.scale(2);

    for home in Starling::HOME {
      for spot in [home * 1.5, home.perp() * 3.0] {
        let spot = spot.as_i16vec2();
        cover.stamp(&starling, spot.x - 40, spot.y - 34);
      }
    }

    cover.stamp(&hawk.scale(2), -124, -30);
    cover.stamp(&leader.scale(2), 34, -26);
    cover.stamp(&stray.scale(2), 84, -52);
    cover.stamp(&Skin::omen()?, 150, 0);
    cover.stamp(&Bitmap::text(GAME.name, Ink::Dusk)?.scale(6), 3, 49);
    cover.stamp(&Bitmap::text(GAME.name, Ink::Bone)?.scale(6), 0, 52);

    Ok(cover)
  }

  pub(crate) fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
  ) -> Result<(), BevyError> {
    let skin = Skin::new(&mut images)?;

    commands.spawn((Sky(Stage::Day), Canvas(Self::bitmap(Stage::Day))));

    commands.spawn(Leader::bundle(&skin));

    for (title, key, width, ink, x, y) in [
      ("SCORE", "score", 5, Ink::Bone, -Self::HUD, Screen::BAND),
      ("ROOST", "time", 3, Ink::Slate, 0, Screen::BAND),
      ("FLOCK", "flock", 2, Ink::Mist, Self::HUD, Screen::BAND),
    ] {
      commands.spawn((
        Readout::bundle(title, key, width, ink),
        Transform::from_xyz(x.into(), y.into(), 1.0),
      ));
    }

    commands.spawn((
      Gauge,
      Label::new(Gauge::text(Scatter::PIPS), Ink::Gold, 1),
      Transform::from_xyz(0.0, (-Screen::BAND).into(), 1.0),
    ));

    Murmur::populate(&mut commands, &skin);

    commands.insert_resource(skin);

    Ok(())
  }

  pub(crate) fn shade(round: Res<Round>, sky: Single<(&mut Canvas, &mut Sky)>) {
    let (mut canvas, mut sky) = sky.into_inner();

    let stage = round.stage();

    if sky.0 != stage {
      sky.0 = stage;
      canvas.0 = Self::bitmap(stage);
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn cover() {
    let cover = Sky::cover().unwrap();
    assert_eq!((cover.width(), cover.height()), (320, 240));
  }

  #[test]
  fn setup() {
    let mut world = World::new();

    world.init_resource::<Assets<Image>>();

    world
      .run_system_once::<_, Result<(), BevyError>, _>(Sky::setup)
      .unwrap()
      .unwrap();

    assert_eq!(
      (
        world.query::<&Canvas>().iter(&world).count(),
        world.query::<&Gauge>().iter(&world).count(),
        world.query::<&Leader>().iter(&world).count(),
        world.query::<&Readout>().iter(&world).count(),
        world.query::<&Starling>().iter(&world).count(),
        world
          .query_filtered::<&Spot, With<Stray>>()
          .iter(&world)
          .map(|spot| spot.0)
          .collect::<Vec<&str>>(),
        world.contains_resource::<Skin>(),
      ),
      (1, 1, 1, 3, 12, vec!["stray"; 2], true),
    );
  }

  #[test]
  fn shade() {
    #[track_caller]
    fn case(elapsed: u64, expected: (Stage, Bitmap)) {
      let mut world = World::new();

      world.insert_resource(Round {
        elapsed: Duration::from_secs(elapsed),
        ..default()
      });

      let sky = world
        .spawn((Sky(Stage::Day), Canvas(Bitmap::new(1, 1))))
        .id();

      world.run_system_once(Sky::shade).unwrap();

      assert_eq!(
        (
          world.get::<Sky>(sky).unwrap().0,
          world.get::<Canvas>(sky).unwrap().0.clone(),
        ),
        expected,
      );
    }

    case(49, (Stage::Day, Bitmap::new(1, 1)));
    case(50, (Stage::Dusk, Sky::bitmap(Stage::Dusk)));
    case(100, (Stage::Night, Sky::bitmap(Stage::Night)));
  }
}
