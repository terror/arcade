use super::*;

pub(crate) struct Sill;

impl Sill {
  const HUD: i16 = 112;

  const MOTTO: &str = "HOLD STILL TO RAIN";

  pub(crate) const POND: f32 = -142.0;

  pub(crate) const SHORE: f32 = -122.0;

  const SKYLINE: [(u16, u16, u16); 9] = [
    (8, 30, 40),
    (44, 22, 62),
    (70, 36, 30),
    (112, 26, 52),
    (144, 40, 24),
    (190, 24, 58),
    (220, 34, 36),
    (260, 28, 66),
    (292, 24, 44),
  ];

  const SUN: (i16, i16) = (138, 84);

  pub(crate) const SURFACE: f32 = -70.0;

  const TWINKLE: f32 = 0.6;

  fn bitmap() -> Bitmap {
    let mut bitmap = Art::frame();

    for (left, width, height) in Self::SKYLINE {
      bitmap.fill(left, 204 - height, width, height, Ink::Dusk);
    }

    bitmap.fill(0, 204, Screen::WIDTH, 16, Ink::Slate);
    bitmap.fill(0, 204, Screen::WIDTH, 1, Ink::Mist);
    bitmap.fill(0, 210, Screen::WIDTH, 10, Ink::Dusk);
    bitmap.fill(2, 186, 32, 18, Ink::Mist);
    bitmap.fill(3, 187, 30, 16, Ink::Night);
    bitmap.fill(3, 190, 30, 13, Ink::Azure);
    bitmap.fill(3, 190, 30, 1, Ink::Aqua);
    bitmap.fill(9, 189, 6, 1, Ink::Jade);
    bitmap.fill(22, 189, 4, 1, Ink::Lime);

    bitmap
  }

  pub(crate) fn cover() -> Result<Bitmap> {
    let skin = Skin::new()?;

    let mut cover = Self::bitmap();

    let planters = [
      Planter {
        growth: 13.0,
        moisture: 80.0,
        ..default()
      },
      Planter {
        growth: 7.0,
        moisture: 20.0,
        ..default()
      },
      Planter {
        growth: 4.0,
        moisture: 100.0,
        ..default()
      },
      Planter::cactus(),
      Planter {
        growth: 10.0,
        moisture: 40.0,
        ..default()
      },
    ];

    for (planter, column) in planters.into_iter().zip(Garden::COLUMNS) {
      cover.stamp(&skin.planter(planter, false, false), column, Pot::Y);
    }

    let mut droplet = Bitmap::new(2, 5);
    droplet.fill(0, 0, 2, 5, Ink::Aqua);

    for (x, y) in [(-8, 48), (3, 40), (-3, -22), (6, -34)] {
      cover.stamp(&droplet, x, y);
    }

    let (x, y) = Self::SUN;

    cover.stamp(&skin.sun[0], x, y);
    cover.stamp(skin.cloud(Mood::Smug, true), 0, 62);
    cover.stamp(&Bitmap::text(GAME.name, Ink::Dusk)?.scale(6), 3, 7);
    cover.stamp(&Bitmap::text(GAME.name, Ink::Bone)?.scale(6), 0, 10);

    Ok(cover)
  }

  pub(crate) fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
  ) -> Result<(), BevyError> {
    let skin = Skin::new()?;

    commands.spawn(Self::bitmap().sprite(&mut images));

    let frames = skin
      .sun
      .iter()
      .map(|frame| images.add(frame.image()))
      .collect::<Vec<Handle<Image>>>();

    let (x, y) = Self::SUN;

    commands.spawn((
      Sprite::from_image(frames[0].clone()),
      Animation::new(frames, Self::TWINKLE),
      Transform::from_xyz(x.into(), y.into(), 1.0),
    ));

    commands.spawn((
      Cloud,
      Spot("cloud"),
      Canvas(skin.cloud(Mood::Smug, false).clone()),
      Transform::from_xyz(0.0, Cloud::Y, 4.0),
    ));

    for (index, column) in Garden::COLUMNS.into_iter().enumerate() {
      commands.spawn((
        Pot(index),
        Canvas(skin.planter(Planter::default(), false, false)),
        Transform::from_xyz(column.into(), Pot::Y.into(), 2.0),
      ));
    }

    for (title, key, width, ink, x) in [
      ("SCORE", "score", 5, Ink::Bone, -Self::HUD),
      ("LOST", "dead", 1, Ink::Slate, 0),
      ("WATER", "water", 3, Ink::Mist, Self::HUD),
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
    let cover = Sill::cover().unwrap();
    assert_eq!((cover.width(), cover.height()), (320, 240));
  }

  #[test]
  fn setup() {
    let mut world = World::new();

    world.init_resource::<Assets<Image>>();

    world
      .run_system_once::<_, Result<(), BevyError>, _>(Sill::setup)
      .unwrap()
      .unwrap();

    assert_eq!(
      world
        .query_filtered::<&Spot, With<Cloud>>()
        .iter(&world)
        .map(|spot| spot.0)
        .collect::<Vec<&str>>(),
      ["cloud"],
    );
  }
}
