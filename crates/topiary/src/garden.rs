use super::*;

pub(crate) struct Garden;

impl Garden {
  pub(crate) const GRID: Grid = Grid {
    columns: 40,
    rows: 24,
    size: 6,
  };

  const PLAQUE: f32 = 86.0;

  const TITLE: i16 = 72;

  fn bitmap() -> Bitmap {
    let mut bitmap = Art::frame();

    bitmap.fill(38, 46, 244, 148, Ink::Dusk);
    bitmap.fill(40, 48, 240, 144, Ink::Void);

    for left in (8..296).step_by(6) {
      bitmap.fill(left, 237, 3, 1, Ink::Dusk);
    }

    bitmap.fill(302, 226, 1, 12, Ink::Mist);
    bitmap.fill(303, 226, 6, 4, Ink::Cherry);

    bitmap
  }

  pub(crate) fn cover() -> Result<Bitmap> {
    let mut cover = Self::bitmap();

    let mut hedge = Hedge::new(Shape::Duck);

    hedge
      .leaves
      .retain(|cell| cell.x < 18 || hedge.target.contains(cell));

    hedge
      .blossoms
      .extend([I16Vec2::new(24, 18), I16Vec2::new(21, 5)]);

    cover.stamp(&hedge.paint(), 0, 0);

    let [blades, _] = Skin::blades()?;
    let [snail, _] = Skin::snail()?;

    let shears = Self::GRID.center(I16Vec2::new(18, 4));

    cover.stamp(&Skin::reticle()?, shears.x, shears.y);
    cover.stamp(&blades, shears.x, shears.y - 9);
    cover.stamp(&snail, 40, 1 - Screen::BAND);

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
      Canvas(Hedge::default().paint()),
      Transform::from_xyz(0.0, 0.0, 1.0),
    ));

    commands.spawn(Shears::bundle(&skin));
    commands.spawn(Snail::bundle(&skin));

    for (title, key, width, ink, x) in [
      ("SCORE", "score", 5, Ink::Bone, -122.0),
      ("MATCH", "match", 3, Ink::Lime, -44.0),
      ("ROUND", "round", 2, Ink::Mist, 30.0),
      ("STRIKES", "strikes", 1, Ink::Cherry, 126.0),
    ] {
      commands.spawn((
        Readout::bundle(title, key, width, ink),
        Transform::from_xyz(x, Screen::BAND.into(), 1.0),
      ));
    }

    commands.spawn((
      Plaque,
      Label::new(Round::default().caption(), Ink::Mist, 1),
      Transform::from_xyz(0.0, Self::PLAQUE, 1.0),
    ));

    commands.insert_resource(skin);

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn cover() {
    let cover = Garden::cover().unwrap();
    assert_eq!((cover.width(), cover.height()), (320, 240));
  }

  #[test]
  fn setup() {
    let mut world = World::new();

    world.init_resource::<Assets<Image>>();

    world
      .run_system_once::<_, Result<(), BevyError>, _>(Garden::setup)
      .unwrap()
      .unwrap();

    let mut spots = world
      .query::<&Spot>()
      .iter(&world)
      .map(|spot| spot.0)
      .collect::<Vec<&str>>();

    spots.sort_unstable();

    assert_eq!(
      (
        world.query::<&Blades>().iter(&world).count(),
        world.query::<&Canvas>().iter(&world).count(),
        world.query::<&Plaque>().iter(&world).count(),
        world.query::<&Readout>().iter(&world).count(),
        world.query::<&Shears>().iter(&world).count(),
        world.query::<&Snail>().iter(&world).count(),
        world.contains_resource::<Skin>(),
        spots,
      ),
      (1, 1, 1, 4, 1, 1, true, vec!["shears", "snail"]),
    );
  }
}
