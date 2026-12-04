use super::*;

pub(crate) struct Meadow;

impl Meadow {
  pub(crate) const EDGE: Vec2 = Vec2::new(150.0, 90.0);

  const HUD: i16 = 112;

  const TUFT: [I16Vec2; 3] =
    [I16Vec2::new(-1, 1), I16Vec2::ZERO, I16Vec2::new(1, 1)];

  fn bitmap() -> Bitmap {
    let mut bitmap = Art::frame();

    let mut rng = Rng::new(11);

    for index in 0..110_u8 {
      let spot =
        Vec2::new(rng.roll() * 304.0 - 152.0, rng.roll() * 184.0 - 94.0)
          .as_i16vec2();

      let ink = match index % 11 {
        0 => Ink::Gold,
        1 => Ink::Orchid,
        2 | 3 => Ink::Jade,
        _ => Ink::Dusk,
      };

      if index % 11 < 2 {
        bitmap.plot(spot + I16Vec2::Y, ink);
        bitmap.plot(spot, Ink::Jade);
      } else {
        for offset in Self::TUFT {
          bitmap.plot(spot + offset, ink);
        }
      }
    }

    bitmap.fill(256, 80, 64, 80, Ink::Dusk);

    for (row, top) in (0_u16..).zip((88..156).step_by(10)) {
      for left in (262..314).step_by(12) {
        bitmap.fill(left + row % 2 * 6, top, 2, 1, Ink::Slate);
      }
    }

    for top in [79, 159] {
      bitmap.fill(255, top, 65, 2, Ink::Ember);
      bitmap.fill(255, top + 2, 65, 1, Ink::Wine);

      for left in (270..320).step_by(16) {
        bitmap.fill(left, top - 2, 2, 5, Ink::Gold);
      }
    }

    for top in [79, 134] {
      bitmap.fill(255, top, 2, 28, Ink::Ember);
    }

    for top in [77, 104, 132, 159] {
      bitmap.fill(254, top, 4, 4, Ink::Gold);
      bitmap.fill(254, top + 4, 4, 1, Ink::Wine);
    }

    bitmap.fill(109, 229, 102, 6, Ink::Slate);
    bitmap.fill(110, 230, 100, 4, Ink::Void);

    bitmap
  }

  pub(crate) fn cover() -> Result<Bitmap> {
    let mut cover = Self::bitmap();

    let [dog, _] = Skin::dog()?;
    let [ewe, trot] = Skin::ewe()?;
    let [goat, _] = Skin::goat()?;
    let [wolf, _] = Skin::wolf()?;

    for (sprite, x, y) in [
      (&wolf, -128, 34),
      (&goat, -104, -66),
      (&dog, -62, -34),
      (&trot, -22, -22),
      (&ewe, 6, -48),
      (&trot, 34, -12),
      (&Skin::sulk()?, 58, -70),
      (&ewe, 128, 14),
      (&ewe, 142, -14),
    ] {
      cover.stamp(sprite, x, y);
    }

    cover.stamp(&Bitmap::text(GAME.name, Ink::Dusk)?.scale(6), 3, 63);
    cover.stamp(&Bitmap::text(GAME.name, Ink::Bone)?.scale(6), 0, 66);

    Ok(cover)
  }

  pub(crate) fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
  ) -> Result<(), BevyError> {
    let skin = Skin::new(&mut images)?;

    commands.spawn(Self::bitmap().sprite(&mut images));

    commands.spawn((
      Dog::default(),
      Gait {
        frames: skin.dog.clone(),
        ..default()
      },
      Sprite::from_image(skin.dog[0].clone()),
      Transform::from_translation(Dog::HOME.extend(3.0)),
    ));

    commands.spawn((
      Spot("gate"),
      Transform::from_translation(Pen::MOUTH.extend(0.0)),
    ));

    commands.spawn((
      Daylight,
      Sprite::from_color(Ink::Gold, Daylight::SIZE),
      Transform::from_xyz(0.0, (-Screen::BAND).into(), 1.0),
    ));

    for (title, key, width, ink, x, y) in [
      ("SCORE", "score", 5, Ink::Bone, -Self::HUD, Screen::BAND),
      ("LOOSE", "sheep", 2, Ink::Slate, 0, Screen::BAND),
      ("ROUND", "round", 2, Ink::Mist, Self::HUD, Screen::BAND),
      ("DUSKS", "fails", 1, Ink::Mist, 100, -Screen::BAND),
    ] {
      commands.spawn((
        Readout::bundle(title, key, width, ink),
        Transform::from_xyz(x.into(), y.into(), 1.0),
      ));
    }

    for (text, x) in [("LIGHT", -70.0), ("/3", 127.0)] {
      commands.spawn((
        Label::new(text, Ink::Mist, 1),
        Transform::from_xyz(x, (-Screen::BAND).into(), 1.0),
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
    let cover = Meadow::cover().unwrap();
    assert_eq!((cover.width(), cover.height()), (320, 240));
  }

  #[test]
  fn setup() {
    let mut world = World::new();

    world.init_resource::<Assets<Image>>();

    world
      .run_system_once::<_, Result<(), BevyError>, _>(Meadow::setup)
      .unwrap()
      .unwrap();

    assert_eq!(
      (
        world.query::<&Daylight>().iter(&world).count(),
        world.query::<&Dog>().iter(&world).count(),
        world.query::<&Label>().iter(&world).count(),
        world.query::<&Readout>().iter(&world).count(),
        world
          .query::<(&Spot, &Transform)>()
          .iter(&world)
          .map(|(spot, transform)| (spot.0, transform.translation))
          .collect::<Vec<(&str, Vec3)>>(),
        world.contains_resource::<Skin>(),
      ),
      (1, 1, 6, 4, vec![("gate", Vec3::new(112.0, 0.0, 0.0))], true),
    );
  }
}
