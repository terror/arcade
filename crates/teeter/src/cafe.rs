use super::*;

pub(crate) struct Cafe;

impl Cafe {
  pub(crate) const FLOOR: f32 = -88.0;

  const HATCH: I16Vec2 = I16Vec2::new(138, 84);

  const HUD: i16 = 112;

  const MOTTO: &str = "DRIVE UNDER THE LEAN";

  fn bitmap() -> Result<Bitmap> {
    let mut bitmap = Art::frame();

    bitmap.fill(0, 179, Screen::WIDTH, 1, Ink::Dusk);
    bitmap.fill(0, 180, Screen::WIDTH, 28, Ink::Void);

    for left in (10..Screen::WIDTH).step_by(20) {
      bitmap.fill(left, 182, 1, 24, Ink::Night);
    }

    bitmap.fill(0, 208, Screen::WIDTH, 12, Ink::Dusk);
    bitmap.fill(0, 208, Screen::WIDTH, 1, Ink::Slate);

    for (top, shift) in [(210, 0), (215, 16)] {
      for left in (shift..Screen::WIDTH).step_by(32) {
        bitmap.fill(left, top, 16, 5, Ink::Night);
      }
    }

    let hatch = Self::hatch()?;

    for side in [-1, 1] {
      bitmap.stamp(&hatch, side * Self::HATCH.x, Self::HATCH.y);
    }

    Ok(bitmap)
  }

  pub(crate) fn cover() -> Result<Bitmap> {
    let mut cover = Self::bitmap()?;

    let tower = Tower {
      dishes: vec![
        Kind::Plate,
        Kind::Plate,
        Kind::Plate,
        Kind::Teapot,
        Kind::Plate,
        Kind::Cake,
        Kind::Plate,
        Kind::Cat,
      ],
      lean: 0.3,
      ..default()
    };

    let pivot = Vec2::new(-24.5, Waiter::TRAY);

    cover.stamp(&Skin::waiter(false)?, -24, -71);

    for (kind, center) in tower.tiers() {
      Self::stamp(&mut cover, kind, pivot + tower.direction() * center)?;
    }

    for (kind, position) in [
      (Kind::Plate, Vec2::new(-96.0, 62.0)),
      (Kind::Cat, Vec2::new(84.0, -34.0)),
      (Kind::Teapot, Vec2::new(124.0, 44.0)),
    ] {
      Self::stamp(&mut cover, kind, position)?;
    }

    cover.stamp(&Bitmap::text(GAME.name, Ink::Dusk)?.scale(6), 3, 33);
    cover.stamp(&Bitmap::text(GAME.name, Ink::Bone)?.scale(6), 0, 36);

    Ok(cover)
  }

  fn hatch() -> Result<Bitmap> {
    let mut bitmap = Bitmap::new(40, 26);

    bitmap.fill(0, 0, 40, 22, Ink::Slate);
    bitmap.fill(1, 1, 38, 21, Ink::Mist);
    bitmap.fill(2, 2, 36, 20, Ink::Void);
    bitmap.stamp(&Skin::chef()?, 0, -4);
    bitmap.stamp(&Art::bar(40, 4, Ink::Ember), 0, -11);

    Ok(bitmap)
  }

  pub(crate) fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
  ) -> Result<(), BevyError> {
    let skin = Skin::new(&mut images)?;

    commands.spawn(Self::bitmap()?.sprite(&mut images));

    commands.spawn((
      Waiter::default(),
      Sprite::from_image(skin.waiter[0].clone()),
      Transform::from_xyz(0.0, Waiter::Y, 2.0),
    ));

    for index in 0..Tower::FULL {
      commands.spawn((Tier(index), Visibility::Hidden));
    }

    commands.spawn((Crown, Spot("tower")));

    for (title, key, width, ink, x) in [
      ("SCORE", "score", 5, Ink::Bone, -Self::HUD),
      ("LEAN", "lean", 2, Ink::Gold, 0),
      ("STACK", "stack", 2, Ink::Mist, Self::HUD),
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

  fn stamp(cover: &mut Bitmap, kind: Kind, position: Vec2) -> Result {
    let position = position.round().as_i16vec2();

    if let Some(frame) = kind.frames()?.first() {
      cover.stamp(frame, position.x, position.y);
    }

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn cover() {
    let cover = Cafe::cover().unwrap();
    assert_eq!((cover.width(), cover.height()), (320, 240));
  }

  #[test]
  fn setup() {
    let mut world = World::new();

    world.init_resource::<Assets<Image>>();

    world
      .run_system_once::<_, Result<(), BevyError>, _>(Cafe::setup)
      .unwrap()
      .unwrap();

    assert_eq!(
      (
        world.query::<&Waiter>().iter(&world).count(),
        world.query::<&Tier>().iter(&world).count(),
        world.query::<&Readout>().iter(&world).count(),
        world
          .query_filtered::<&Spot, With<Crown>>()
          .single(&world)
          .unwrap()
          .0,
        world.contains_resource::<Skin>(),
      ),
      (1, 16, 3, "tower", true),
    );
  }
}
