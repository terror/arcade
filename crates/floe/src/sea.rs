use super::*;

pub(crate) struct Sea;

impl Sea {
  pub(crate) const GRID: Grid = Grid {
    columns: 21,
    rows: 13,
    size: 12,
  };

  const HUD: i16 = 112;

  pub(crate) const START: I16Vec2 = I16Vec2::new(10, 6);

  const TITLE: i16 = 78;

  const WAVES: Grid = Grid {
    columns: 38,
    rows: 24,
    size: 8,
  };

  fn bitmap() -> Bitmap {
    let mut bitmap = Art::frame();

    let mut wave = Bitmap::new(4, 2);
    wave.fill(1, 0, 2, 1, Ink::Dusk);
    wave.fill(0, 1, 1, 1, Ink::Dusk);
    wave.fill(3, 1, 1, 1, Ink::Dusk);

    let mut rng = Rng::new(7);

    let cells = Self::WAVES.cells().collect::<Vec<I16Vec2>>();

    for _ in 0..80 {
      if let Some(cell) = rng.pick(&cells) {
        let center = Self::WAVES.center(cell);
        bitmap.stamp(&wave, center.x, center.y);
      }
    }

    bitmap
  }

  pub(crate) fn cover() -> Result<Bitmap> {
    let mut cover = Self::bitmap();

    let mut ice = Ice::default();

    ice.melt();
    ice.melt();

    for (column, row, passes) in [
      (4, 5, 1),
      (5, 5, 1),
      (6, 5, 1),
      (6, 6, 1),
      (7, 6, 1),
      (8, 6, 1),
      (9, 6, 1),
      (10, 6, 1),
      (3, 4, 2),
      (4, 4, 2),
      (13, 3, 2),
      (14, 3, 2),
      (14, 4, 2),
    ] {
      for _ in 0..passes {
        ice.leave(I16Vec2::new(column, row));
      }
    }

    cover.stamp(&ice.paint(), 0, 0);

    let [fish, _] = Skin::fish()?;
    let [orca, _] = Skin::orca()?;
    let [penguin, _] = Skin::penguin()?;

    for (sprite, column, row) in [
      (&fish, 15, 6),
      (&fish, 15, 9),
      (&fish, 7, 8),
      (&orca, 14, 3),
      (&penguin, 11, 6),
    ] {
      let center = Self::GRID.center(I16Vec2::new(column, row));
      cover.stamp(sprite, center.x, center.y);
    }

    cover.stamp(
      &Bitmap::text(GAME.name, Ink::Dusk)?.scale(6),
      3,
      Self::TITLE - 3,
    );

    cover.stamp(
      &Bitmap::text(GAME.name, Ink::Bone)?.scale(6),
      0,
      Self::TITLE,
    );

    Ok(cover)
  }

  pub(crate) fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
  ) -> Result<(), BevyError> {
    let skin = Skin::new(&mut images)?;

    commands.spawn(Self::bitmap().sprite(&mut images));

    commands.spawn((
      Canvas(Ice::default().paint()),
      Transform::from_xyz(0.0, 0.0, 1.0),
    ));

    commands.spawn((Beacon, Transform::default()));
    commands.spawn(Orca::bundle(&skin));
    commands.spawn(Penguin::bundle(&skin));

    for (title, key, width, ink, x, y) in [
      ("SCORE", "score", 5, Ink::Bone, -Self::HUD, Screen::BAND),
      ("FISH", "fish", 2, Ink::Mist, Self::HUD, Screen::BAND),
      ("THAW", "thaw", 2, Ink::Slate, 0, -Screen::BAND),
    ] {
      commands.spawn((
        Readout::bundle(title, key, width, ink),
        Transform::from_xyz(x.into(), y.into(), 1.0),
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
    let cover = Sea::cover().unwrap();
    assert_eq!((cover.width(), cover.height()), (320, 240));
  }

  #[test]
  fn setup() {
    let mut world = World::new();

    world.init_resource::<Assets<Image>>();

    world
      .run_system_once::<_, Result<(), BevyError>, _>(Sea::setup)
      .unwrap()
      .unwrap();

    assert_eq!(
      (
        world.query::<&Beacon>().iter(&world).count(),
        world.query::<&Canvas>().iter(&world).count(),
        world.query::<&Orca>().iter(&world).count(),
        world.query::<&Penguin>().iter(&world).count(),
        world.query::<&Readout>().iter(&world).count(),
        world.contains_resource::<Skin>(),
      ),
      (1, 1, 1, 1, 3, true),
    );
  }
}
