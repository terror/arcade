use super::*;

pub(crate) struct Sky;

impl Sky {
  const BAND: u16 = 20;

  const HUD: i16 = 112;

  const LINE: f32 = 0.0;

  const MARGIN: u16 = 140;

  const MOON: I16Vec2 = I16Vec2::new(112, 68);

  const MOTTO: &str = "HOLD TO ORBIT - LET GO TO FLY";

  const STARS: Grid = Grid {
    columns: 76,
    rows: 49,
    size: 4,
  };

  fn bitmap() -> Bitmap {
    let mut bitmap = Art::arena();

    let mut rng = Rng::new(11);

    let cells = Self::STARS.cells().collect::<Vec<I16Vec2>>();

    for _ in 0..70 {
      if let Some(cell) = rng.pick(&cells) {
        bitmap.plot(Self::STARS.center(cell), Ink::Dusk);
      }
    }

    bitmap.disc(Self::MOON, 11, Ink::Mist);
    bitmap.disc(Self::MOON + I16Vec2::new(5, 3), 10, Ink::Night);

    bitmap
  }

  pub(crate) fn cover() -> Result<Bitmap> {
    let mut cover = Self::bitmap();

    for (level, x, y) in [(3, -104, -52), (2, -72, 58), (3, 84, -50)] {
      cover.stamp(&Skin::lamp(level)?, x, y);
    }

    let [glow, _] = Skin::firefly()?;

    for (x, y) in [(40, 52), (-12, -72), (132, 16)] {
      cover.stamp(&glow, x, y);
    }

    let [moth, _] = Skin::moth()?;

    cover.stamp(&moth, -84, -32);
    cover.stamp(&Bitmap::text(GAME.name, Ink::Dusk)?.scale(6), 3, -3);
    cover.stamp(&Bitmap::text(GAME.name, Ink::Bone)?.scale(6), 0, 0);

    Ok(cover)
  }

  fn mask() -> Bitmap {
    let frame = Art::arena();

    let mut mask =
      Bitmap::new(frame.width(), frame.height() + Self::MARGIN * 2);

    mask.fill(0, 0, frame.width(), Self::MARGIN, Ink::Void);

    mask.fill(
      0,
      frame.height() + Self::MARGIN,
      frame.width(),
      Self::MARGIN,
      Ink::Void,
    );

    for (x, y, ink) in frame.pixels() {
      if y < Self::BAND || y >= frame.height() - Self::BAND {
        mask.fill(x, y + Self::MARGIN, 1, 1, ink);
      }
    }

    mask
  }

  pub(crate) fn scroll(
    flier: Single<&mut Transform, With<Flier>>,
    mut climb: ResMut<Climb>,
    mut course: ResMut<Course>,
  ) -> f32 {
    let mut flier = flier.into_inner();

    let shift = flier.translation.y - Self::LINE;

    if shift <= 0.0 {
      return 0.0;
    }

    flier.translation.y = Self::LINE;
    climb.rise(shift);
    course.top.y -= shift;

    shift
  }

  pub(crate) fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
  ) -> Result<(), BevyError> {
    let skin = Skin::new(&mut images)?;

    commands.spawn(Self::bitmap().sprite(&mut images));

    commands.spawn((
      Self::mask().sprite(&mut images),
      Transform::from_xyz(0.0, 0.0, 4.0),
    ));

    commands.spawn((
      Flier::default(),
      Animation::new(skin.moth.to_vec(), Flier::FLAP),
      Spot("moth"),
      Sprite::from_image(skin.moth[0].clone()),
      Transform::from_xyz(0.0, 0.0, 3.0),
    ));

    for (title, key, width, ink, x) in [
      ("SCORE", "score", 5, Ink::Bone, -Self::HUD),
      ("HEIGHT", "height", 5, Ink::Mist, Self::HUD),
    ] {
      commands.spawn((
        Readout::bundle(title, key, width, ink),
        Transform::from_xyz(x.into(), Screen::BAND.into(), 5.0),
      ));
    }

    commands.spawn((
      Label::new(Self::MOTTO, Ink::Slate, 1),
      Transform::from_xyz(0.0, (-Screen::BAND).into(), 5.0),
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
    let cover = Sky::cover().unwrap();
    assert_eq!((cover.width(), cover.height()), (320, 240));
  }

  #[test]
  fn mask() {
    let mask = Sky::mask();

    assert_eq!(
      (mask.size(), mask.pixels().count()),
      (Vec2::new(320.0, 520.0), 320 * 320),
    );
  }

  #[test]
  fn scroll() {
    #[track_caller]
    fn case(y: f32, expected: (f32, f32, u32, f32)) {
      let mut world = World::new();

      world.init_resource::<Climb>();

      world.insert_resource(Course {
        count: 4,
        top: Vec2::new(0.0, 100.0),
      });

      let flier = world
        .spawn((Flier::default(), Transform::from_xyz(0.0, y, 3.0)))
        .id();

      let shift = world.run_system_once(Sky::scroll).unwrap();

      assert_eq!(
        (
          shift,
          world.get::<Transform>(flier).unwrap().translation.y,
          world.resource::<Climb>().height,
          world.resource::<Course>().top.y,
        ),
        expected,
      );
    }

    case(-4.0, (0.0, -4.0, 0, 100.0));
    case(4.0, (4.0, 0.0, 4, 96.0));
  }
}
