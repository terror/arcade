use super::*;

pub(crate) struct Depot;

impl Depot {
  const HUD: i16 = 112;

  const TICKER: i16 = 56;

  fn bitmap() -> Bitmap {
    let mut bitmap = Art::frame();

    for direction in Direction::ALL {
      let chute = Self::chute(direction).as_i16vec2();
      bitmap.stamp(&Skin::hatch(), chute.x, chute.y);
    }

    for x in [-30, 58] {
      bitmap.stamp(&Art::brick(4, 12, Ink::Wine), x, -28);
    }

    bitmap.stamp(&Art::brick(96, 8, Ink::Wine), 14, -18);
    bitmap.stamp(&Art::bar(22, 4, Ink::Slate), 44, -12);

    bitmap
  }

  pub(crate) fn chute(direction: Direction) -> Vec2 {
    match direction {
      Direction::Down => Vec2::new(0.0, -80.0),
      Direction::Left => Vec2::new(-136.0, -4.0),
      Direction::Right => Vec2::new(136.0, -4.0),
      Direction::Up => Vec2::new(0.0, 80.0),
    }
  }

  pub(crate) fn cover() -> Result<Bitmap> {
    let mut cover = Self::bitmap();

    let signs = Signs::default();

    for direction in Direction::ALL {
      let chute = Self::chute(direction).as_i16vec2();

      cover.stamp(
        &Skin::plaque(signs.shape(direction), false)?,
        chute.x,
        chute.y,
      );
    }

    let belt = Belt::CENTER.as_i16vec2();

    cover.stamp(&Skin::belt(0), belt.x, belt.y);
    cover.stamp(&Bitmap::text(GAME.name, Ink::Dusk)?.scale(6), 3, 38);
    cover.stamp(&Bitmap::text(GAME.name, Ink::Bone)?.scale(6), 0, 41);

    let home = Pelican::HOME.as_i16vec2();

    cover.stamp(&Skin::pelican(false)?, home.x, home.y);

    for (kind, shape, position) in [
      (Kind::Plain, Shape::Square, Pelican::BEAK),
      (Kind::Ticking, Shape::Star, Belt::slot(1)),
      (Kind::Plain, Shape::Circle, Belt::slot(2)),
      (Kind::Fragile, Shape::Triangle, Belt::slot(4)),
      (Kind::Plain, Shape::Triangle, Vec2::new(86.0, -4.0)),
    ] {
      let package = Package {
        kind,
        shape,
        slot: 0,
        stamped: false,
      };

      let position = position.as_i16vec2();

      cover.stamp(&Skin::parcel(package, false)?, position.x, position.y);
    }

    let paper = Paper::REST.as_i16vec2();

    cover.stamp(&Skin::paper()?, paper.x, paper.y);

    Ok(cover)
  }

  pub(crate) fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
  ) -> Result<(), BevyError> {
    let skin = Skin::new(&mut images)?;

    commands.spawn(Self::bitmap().sprite(&mut images));

    commands.spawn((
      Animation::new(skin.belt.clone(), Belt::ROLL),
      Sprite::from_image(skin.belt.first().cloned().unwrap_or_default()),
      Transform::from_translation(Belt::CENTER.extend(1.0)),
    ));

    commands.spawn((
      Animation::new(skin.pelican.clone(), Pelican::BLINK),
      Sprite::from_image(skin.pelican.first().cloned().unwrap_or_default()),
      Transform::from_translation(Pelican::HOME.extend(2.0)),
    ));

    commands.spawn((
      Paper,
      Sprite::from_image(skin.paper.clone()),
      Transform::from_translation(Paper::REST.extend(Paper::LAYER)),
      Visibility::Hidden,
    ));

    for direction in Direction::ALL {
      commands.spawn((
        Sign(direction),
        Transform::from_translation(Self::chute(direction).extend(1.0)),
      ));
    }

    for (title, key, width, ink, x, y) in [
      ("SCORE", "score", 5, Ink::Bone, -Self::HUD, Screen::BAND),
      ("ERRORS", "errors", 1, Ink::Mist, -6, Screen::BAND),
      ("SORTED", "sorted", 3, Ink::Mist, Self::HUD, Screen::BAND),
      ("STREAK", "streak", 2, Ink::Slate, -Self::HUD, -Screen::BAND),
    ] {
      commands.spawn((
        Readout::bundle(title, key, width, ink),
        Transform::from_xyz(x.into(), y.into(), 1.0),
      ));
    }

    commands.spawn((
      Label::new("/3", Ink::Mist, 1),
      Transform::from_xyz(24.0, Screen::BAND.into(), 1.0),
    ));

    commands.spawn((
      Ticker,
      Label::new(Ticker::MOTTO, Ink::Slate, 1),
      Transform::from_xyz(Self::TICKER.into(), (-Screen::BAND).into(), 1.0),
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
    let cover = Depot::cover().unwrap();
    assert_eq!((cover.width(), cover.height()), (320, 240));
  }

  #[test]
  fn setup() {
    let mut world = World::new();

    world.init_resource::<Assets<Image>>();

    world
      .run_system_once::<_, Result<(), BevyError>, _>(Depot::setup)
      .unwrap()
      .unwrap();

    assert_eq!(
      (
        world.query::<&Animation>().iter(&world).count(),
        world.query::<&Paper>().iter(&world).count(),
        world.query::<&Readout>().iter(&world).count(),
        world.query::<&Sign>().iter(&world).count(),
        world.query::<&Ticker>().iter(&world).count(),
        world.contains_resource::<Skin>(),
      ),
      (2, 1, 4, 4, 1, true),
    );
  }
}
