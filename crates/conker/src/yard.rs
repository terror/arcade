use super::*;

pub(crate) struct Yard;

impl Yard {
  pub(crate) const EDGE: Vec2 = Vec2::new(152.0, 96.0);

  const HUD: i16 = 112;

  pub(crate) const LIMIT: Vec2 = Vec2::new(148.0, 92.0);

  const MOTTO: &str = "ONLY A FAST CONKER CRACKS";

  const TUFTS: u8 = 70;

  fn bitmap() -> Result<Bitmap> {
    let mut bitmap = Art::arena();

    let tuft = Bitmap::parse(
      "
      2.2
      .2.
      ",
    )?;

    let mut rng = Rng::new(11);

    for _ in 0..Self::TUFTS {
      let point = ((Vec2::new(rng.roll(), rng.roll()) * 2.0 - 1.0)
        * Self::LIMIT)
        .as_i16vec2();

      bitmap.stamp(&tuft, point.x, point.y);
    }

    Ok(bitmap)
  }

  pub(crate) fn cover() -> Result<Bitmap> {
    let mut cover = Self::bitmap()?;

    let kid = Vec2::new(-52.0, -52.0);

    let nut = Nut {
      position: kid + Vec2::new(38.0, 22.0),
      tail: kid + Vec2::new(30.0, 34.0),
      velocity: Vec2::new(200.0, -200.0),
    };

    let [husk, _] = Kind::Husk.frames()?;
    let [wasp, flap] = Kind::Wasp.frames()?;
    let [stand, _] = Skin::kid()?;

    cover.stamp(&Cord::paint(&nut, kid), -52, -52);
    cover.stamp(&stand, -52, -52);

    for (frame, x, y) in [
      (&wasp, 30, -42),
      (&flap, 78, -66),
      (&wasp, -118, -30),
      (&flap, -96, 76),
      (&wasp, 104, 78),
      (&husk, 122, -34),
      (&husk, -20, 80),
    ] {
      cover.stamp(frame, x, y);
    }

    cover.stamp(&Bitmap::text(GAME.name, Ink::Dusk)?.scale(6), 3, 23);
    cover.stamp(&Bitmap::text(GAME.name, Ink::Bone)?.scale(6), 0, 26);

    Ok(cover)
  }

  pub(crate) fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
  ) -> Result<(), BevyError> {
    let skin = Skin::new(&mut images)?;

    commands.spawn(Self::bitmap()?.sprite(&mut images));

    commands.spawn((
      Kid::default(),
      Spot("kid"),
      Sprite::from_image(skin.kid[0].clone()),
      Animation::new(skin.kid.to_vec(), 0.18),
      Transform::from_xyz(0.0, 0.0, 3.0),
    ));

    commands.spawn(Nut::default());

    commands.spawn((
      Cord,
      Canvas(Bitmap::new(Cord::SIZE, Cord::SIZE)),
      Transform::from_xyz(0.0, 0.0, 2.0),
    ));

    for (title, key, width, ink, x, y) in [
      ("SCORE", "score", 5, Ink::Bone, -Self::HUD, Screen::BAND),
      ("COMBO", "combo", 2, Ink::Gold, 0, Screen::BAND),
      ("HEARTS", "hearts", 1, Ink::Cherry, Self::HUD, Screen::BAND),
      ("SPEED", "speed", 3, Ink::Mist, Self::HUD, -Screen::BAND),
    ] {
      commands.spawn((
        Readout::bundle(title, key, width, ink),
        Transform::from_xyz(x.into(), y.into(), 1.0),
      ));
    }

    commands.spawn((
      Label::new(Self::MOTTO, Ink::Slate, 1),
      Transform::from_xyz(-60.0, (-Screen::BAND).into(), 1.0),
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
      world
        .query_filtered::<&Spot, With<Kid>>()
        .iter(&world)
        .map(|spot| spot.0)
        .collect::<Vec<&str>>(),
      ["kid"],
    );
  }
}
