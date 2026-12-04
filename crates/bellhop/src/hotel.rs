use super::*;

pub(crate) struct Hotel;

impl Hotel {
  const CAST: [(Kind, i16, u8, u8); 10] = [
    (Kind::Imp, 12, 5, 1),
    (Kind::Ghost, -12, 5, 2),
    (Kind::Vampire, -36, 5, 3),
    (Kind::Giant, -36, 6, 1),
    (Kind::Imp, -56, 6, 4),
    (Kind::Slime, -36, 2, 6),
    (Kind::Chef, -56, 2, 4),
    (Kind::Imp, -76, 2, 1),
    (Kind::Ghost, -36, 1, 3),
    (Kind::Slime, -56, 1, 5),
  ];

  pub(crate) const FLOORS: u8 = 6;

  pub(crate) const GROUND: i16 = -93;

  const HUD: i16 = 112;

  const MOTTO: &str = "TAP FOR THE EXPRESS";

  pub(crate) const PITCH: i16 = 32;

  pub(crate) const ROOF: f32 = 96.0;

  pub(crate) const ROOMS: [i16; 2] = [58, 98];

  fn bitmap() -> Result<Bitmap> {
    let mut bitmap = Art::arena();

    Self::fill(&mut bitmap, -156, 100, 312, 4, Ink::Dusk);
    Self::fill(&mut bitmap, -156, -96, 312, 4, Ink::Dusk);

    for floor in 1..=Self::FLOORS {
      let feet = Self::feet(floor);

      Self::fill(&mut bitmap, -156, feet, 312, 3, Ink::Slate);
      Self::fill(&mut bitmap, -156, feet, 312, 1, Ink::Mist);
      Self::fill(&mut bitmap, -156, feet + 27, 312, 1, Ink::Dusk);
      Self::fill(&mut bitmap, -156, feet + 22, 10, 22, Ink::Void);

      for room in Self::ROOMS {
        Self::fill(&mut bitmap, room - 6, feet + 20, 12, 20, Ink::Dusk);
        Self::fill(&mut bitmap, room + 2, feet + 10, 2, 2, Ink::Slate);
      }

      bitmap.stamp(
        &Bitmap::text(&floor.to_string(), Ink::Slate)?.scale(2),
        138,
        feet + 13,
      );
    }

    Self::fill(&mut bitmap, -22, 96, 44, 192, Ink::Void);
    Self::fill(&mut bitmap, -22, 96, 1, 192, Ink::Dusk);
    Self::fill(&mut bitmap, 21, 96, 1, 192, Ink::Dusk);

    Ok(bitmap)
  }

  pub(crate) fn cover() -> Result<Bitmap> {
    let mut cover = Self::bitmap()?;

    cover.stamp(&Skin::cabin(true, false), 0, Self::feet(5) + Car::RISE);

    for (kind, x, floor, goal) in Self::CAST {
      let [frame, _] = kind.frames()?;

      let feet = Self::feet(floor);

      let height = i16::try_from(frame.height()).unwrap_or_default();

      cover.stamp(&frame, x, feet + height / 2);

      cover.stamp(
        &Bitmap::text(&goal.to_string(), Ink::Gold)?,
        x,
        feet + height + 5,
      );
    }

    cover.stamp(&Bitmap::text(GAME.name, Ink::Dusk)?.scale(6), 3, -1);
    cover.stamp(&Bitmap::text(GAME.name, Ink::Bone)?.scale(6), 0, 2);

    Ok(cover)
  }

  pub(crate) fn feet(floor: u8) -> i16 {
    Self::GROUND + Self::PITCH * i16::from(floor.saturating_sub(1))
  }

  fn fill(
    bitmap: &mut Bitmap,
    left: i16,
    top: i16,
    width: u16,
    height: u16,
    ink: Ink,
  ) {
    bitmap.fill(
      (160 + left).unsigned_abs(),
      (120 - top).unsigned_abs(),
      width,
      height,
      ink,
    );
  }

  pub(crate) fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
  ) -> Result<(), BevyError> {
    let skin = Skin::new(&mut images)?;

    let lift = Lift::default();

    commands.spawn(Self::bitmap()?.sprite(&mut images));

    commands.spawn((
      Cable,
      Sprite::from_color(Ink::Slate, Cable::SIZE),
      Transform::from_xyz(0.0, Self::ROOF, Cable::LAYER),
    ));

    commands.spawn((
      Car,
      Spot("car"),
      Sprite::from_image(skin.car(false, false)),
      Transform::from_xyz(0.0, lift.center(), Car::LAYER),
    ));

    for (title, key, width, ink, x) in [
      ("SCORE", "score", 5, Ink::Bone, -Self::HUD),
      ("FLOOR", "floor", 1, Ink::Mist, 0),
      ("STORMED", "stormed", 1, Ink::Mist, Self::HUD),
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
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn cover() {
    let cover = Hotel::cover().unwrap();
    assert_eq!((cover.width(), cover.height()), (320, 240));
  }

  #[test]
  fn feet() {
    assert_eq!([1, 4, 6].map(Hotel::feet), [-93, 3, 67]);
  }

  #[test]
  fn setup() {
    let mut world = World::new();

    world.init_resource::<Assets<Image>>();

    world
      .run_system_once::<_, Result<(), BevyError>, _>(Hotel::setup)
      .unwrap()
      .unwrap();

    let (car, spot) = world
      .query_filtered::<(&Transform, &Spot), With<Car>>()
      .single(&world)
      .map(|(transform, spot)| (transform.translation, spot.0))
      .unwrap();

    assert_eq!(
      (
        car,
        spot,
        world.query::<&Cable>().iter(&world).count(),
        world.query::<&Readout>().iter(&world).count(),
        world.query::<&Label>().iter(&world).count(),
        world.contains_resource::<Skin>(),
      ),
      (Vec3::new(0.0, -81.0, 2.0), "car", 1, 3, 4, true),
    );
  }
}
