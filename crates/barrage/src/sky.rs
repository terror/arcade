use super::*;

pub(crate) struct Sky;

impl Sky {
  const HUD: i16 = 112;

  const STARS: Grid = Grid {
    columns: 78,
    rows: 50,
    size: 4,
  };

  pub(crate) const WIDTH: f32 = 312.0;

  fn bitmap() -> Bitmap {
    let mut bitmap = Art::arena();

    let mut star = Bitmap::new(1, 1);
    star.fill(0, 0, 1, 1, Ink::Dusk);

    let mut rng = Rng::new(7);

    let cells = Self::STARS.cells().collect::<Vec<I16Vec2>>();

    for _ in 0..90 {
      if let Some(cell) = rng.pick(&cells) {
        let center = Self::STARS.center(cell);
        bitmap.stamp(&star, center.x, center.y);
      }
    }

    bitmap
  }

  pub(crate) fn cover() -> Result<Bitmap> {
    let mut cover = Self::bitmap();

    for drone in Drone::all() {
      let [frame, _] = drone.kind().frames()?;
      let home = drone.home();
      cover.stamp(&frame, home.x + (drone.row % 2 * 2 - 1) * 6, home.y);
    }

    cover.stamp(&Skin::ship()?, -24, Ship::Y);
    cover.stamp(&Skin::shot(), -24, -64);
    cover.stamp(&Skin::bomb(), 40, -56);
    cover.stamp(&Bitmap::text(GAME.name, Ink::Dusk)?.scale(6), 3, -25);
    cover.stamp(&Bitmap::text(GAME.name, Ink::Bone)?.scale(6), 0, -22);

    Ok(cover)
  }

  pub(crate) fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
  ) -> Result<(), BevyError> {
    let skin = Skin::new(&mut images)?;

    commands.spawn(Self::bitmap().sprite(&mut images));

    commands.spawn((
      Ship,
      Spot("ship"),
      Sprite::from_image(skin.ship.clone()),
      Transform::from_xyz(0.0, Ship::Y.into(), 2.0),
    ));

    for (title, key, width, ink, x, y) in [
      ("SCORE", "score", 5, Ink::Bone, -Self::HUD, Screen::BAND),
      ("WAVE", "wave", 2, Ink::Mist, Self::HUD, Screen::BAND),
      ("SHIPS", "lives", 1, Ink::Slate, 0, -Screen::BAND),
    ] {
      commands.spawn((
        Readout::bundle(title, key, width, ink),
        Transform::from_xyz(x.into(), y.into(), 1.0),
      ));
    }

    Swarm::spawn(&mut commands, &skin);

    commands.insert_resource(skin);

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*, bevy::ecs::system::RunSystemOnce, std::collections::BTreeMap,
  };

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

    let spots = world.query::<&Spot>().iter(&world).fold(
      BTreeMap::<&str, usize>::new(),
      |mut spots, spot| {
        *spots.entry(spot.0).or_default() += 1;
        spots
      },
    );

    assert_eq!(spots, BTreeMap::from([("drone", 32), ("ship", 1)]));
  }
}
