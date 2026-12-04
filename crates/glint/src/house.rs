use super::*;

pub(crate) struct House;

impl House {
  const GLANCE: f32 = 0.8;

  pub(crate) const GRID: Grid = Grid {
    columns: 12,
    rows: 8,
    size: 24,
  };

  const HUD: i16 = 112;

  const LAMP: I16Vec2 = I16Vec2::new(-153, 12);

  const MOTTO: &str = "FLIP MIRRORS TO FEED THE LIGHT";

  fn bitmap() -> Bitmap {
    let mut bitmap = Art::frame();

    bitmap.fill(14, 22, 292, 196, Ink::Slate);
    bitmap.fill(15, 23, 290, 194, Ink::Mist);
    bitmap.fill(16, 24, 288, 192, Ink::Void);

    for left in (40..304).step_by(24) {
      bitmap.fill(left, 24, 1, 192, Ink::Night);
    }

    for top in (48..216).step_by(24) {
      bitmap.fill(16, top, 288, 1, Ink::Night);
    }

    bitmap.fill(14, 104, 2, 8, Ink::Gold);

    bitmap
  }

  pub(crate) fn cover() -> Result<Bitmap> {
    let mut cover = Self::bitmap();

    cover.stamp(&Mirrors::default().paint()?, 0, 0);

    let [lamp, _] = Self::lamp()?;

    cover.stamp(&lamp, Self::LAMP.x, Self::LAMP.y);

    for (column, row, kind, mood, stage) in [
      (4, 5, Kind::Seedling, Mood::Calm, Stage::Bud),
      (2, 7, Kind::Seedling, Mood::Calm, Stage::Bloom),
      (3, 2, Kind::Seedling, Mood::Uneasy, Stage::Sprout),
      (7, 5, Kind::Seedling, Mood::Frantic, Stage::Shoot),
      (9, 2, Kind::Mushroom, Mood::Calm, Stage::Bud),
      (10, 6, Kind::Mushroom, Mood::Calm, Stage::Shoot),
      (7, 0, Kind::Seedling, Mood::Spent, Stage::Wilt),
    ] {
      let [frame, _] = Look { kind, mood, stage }.frames()?;

      let center = Self::GRID.center(I16Vec2::new(column, row));

      cover.stamp(&frame, center.x, center.y);
    }

    let [reticle, _] = Reticle::frames();

    let center = Self::GRID.center(Cursor::default().0);

    cover.stamp(&reticle, center.x, center.y);
    cover.stamp(&Bitmap::text(GAME.name, Ink::Dusk)?.scale(6), 3, -3);
    cover.stamp(&Bitmap::text(GAME.name, Ink::Bone)?.scale(6), 0, 0);

    Ok(cover)
  }

  fn lamp() -> Result<[Bitmap; 2]> {
    Ok([
      Bitmap::parse(
        "
        ....8888....
        ..88888888..
        .8888888888.
        .8888888888.
        888088880888
        888088880888
        888888888888
        888788887888
        .8887777888.
        .8888888888.
        ..88888888..
        ....8888....
        ",
      )?,
      Bitmap::parse(
        "
        ....8888....
        ..88888888..
        .8888888888.
        .8888888888.
        888808888088
        888808888088
        888888888888
        888788887888
        .8887777888.
        .8888888888.
        ..88888888..
        ....8888....
        ",
      )?,
    ])
  }

  pub(crate) fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
  ) -> Result<(), BevyError> {
    commands.spawn(Self::bitmap().sprite(&mut images));

    commands.spawn((
      Canvas(Bitmap::new(Screen::WIDTH, Screen::HEIGHT)),
      Transform::from_xyz(0.0, 0.0, 1.0),
    ));

    let lamp = Self::lamp()?.map(|frame| images.add(frame.image()));

    commands.spawn((
      Skin::animate(lamp, Self::GLANCE),
      Transform::from_translation(Self::LAMP.as_vec2().extend(2.0)),
    ));

    let reticle = Reticle::frames().map(|frame| images.add(frame.image()));

    commands.spawn((
      Reticle,
      Skin::animate(reticle, Reticle::PULSE),
      Spot("reticle"),
      Transform::from_translation(
        Self::GRID.center(Cursor::default().0).as_vec2().extend(3.0),
      ),
    ));

    commands.spawn(Hint);

    for (title, key, width, ink, x) in [
      ("SCORE", "score", 5, Ink::Bone, -Self::HUD),
      ("BLOOMS", "bloomed", 3, Ink::Mist, 0),
      ("WILTED", "wilted", 1, Ink::Mist, Self::HUD),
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

    commands.insert_resource(Skin::new(&mut images)?);

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn cover() {
    let cover = House::cover().unwrap();
    assert_eq!((cover.width(), cover.height()), (320, 240));
  }

  #[test]
  fn setup() {
    let mut world = World::new();

    world.init_resource::<Assets<Image>>();

    world
      .run_system_once::<_, Result<(), BevyError>, _>(House::setup)
      .unwrap()
      .unwrap();

    assert_eq!(
      (
        world.query::<&Animation>().iter(&world).count(),
        world.query::<&Canvas>().iter(&world).count(),
        world.query::<&Hint>().iter(&world).count(),
        world.query::<&Readout>().iter(&world).count(),
        world
          .query_filtered::<&Spot, With<Reticle>>()
          .single(&world)
          .unwrap()
          .0,
        world
          .query_filtered::<&Transform, With<Reticle>>()
          .single(&world)
          .unwrap()
          .translation,
        world.contains_resource::<Skin>(),
      ),
      (2, 1, 1, 3, "reticle", Vec3::new(-132.0, 12.0, 3.0), true,),
    );
  }
}
