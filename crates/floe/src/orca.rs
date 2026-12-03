use super::*;

#[derive(Component)]
pub(crate) struct Orca;

impl Orca {
  const HASTE: f32 = 6.0;

  const HOME: Vec2 = Vec2::new(-146.0, -90.0);

  const JOLT: f32 = 3.0;

  const LAYER: f32 = 2.0;

  const REACH: f32 = 0.5;

  const RING: i16 = 2;

  const SPEED: f32 = 22.0;

  const SWISH: f32 = 0.3;

  pub(crate) fn bundle(skin: &Skin) -> impl Bundle {
    (
      Self,
      Animation::new(skin.orca.to_vec(), Self::SWISH),
      Glide {
        speed: Self::SPEED,
        target: Self::HOME,
      },
      Sprite::from_image(skin.orca[0].clone()),
      Transform::from_translation(Self::HOME.extend(Self::LAYER)),
      Visibility::Hidden,
    )
  }

  pub(crate) fn hunt(
    orca: Single<(&mut Glide, &Transform, &mut Visibility), With<Orca>>,
    mut commands: Commands,
    mut ice: ResMut<Ice>,
    mut rng: ResMut<Rng>,
    mut shake: ResMut<Shake>,
  ) {
    let (mut glide, transform, mut visibility) = orca.into_inner();

    if ice.ring < Self::RING {
      return;
    }

    visibility.set_if_neq(Visibility::Inherited);

    if transform.translation.xy().distance(glide.target) > Self::REACH {
      return;
    }

    if let Some(cell) = Sea::GRID
      .cell(glide.target)
      .filter(|cell| ice.tiles.get(cell) == Some(&Tile::Cracked))
    {
      ice.tiles.remove(&cell);
      shake.jolt(Self::JOLT);
      Burst::spawn(&mut commands, glide.target, Ink::Aqua, 8);
    }

    let target = ice
      .pick(&mut rng, Tile::Cracked, &[])
      .or_else(|| ice.pick(&mut rng, Tile::Solid, &[]))
      .map_or(glide.target, |cell| Sea::GRID.center(cell).as_vec2());

    *glide = Glide {
      speed: Self::SPEED + Self::HASTE * f32::from(ice.ring),
      target,
    };
  }

  pub(crate) fn reset(
    orca: Single<(&mut Glide, &mut Transform, &mut Visibility), With<Orca>>,
  ) {
    let (mut glide, mut transform, mut visibility) = orca.into_inner();

    glide.target = Self::HOME;
    transform.translation = Self::HOME.extend(Self::LAYER);
    *visibility = Visibility::Hidden;
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  fn world(ice: Ice, target: Vec2) -> (World, Entity) {
    let mut world = World::new();

    world.insert_resource(ice);
    world.insert_resource(Rng::new(1));
    world.init_resource::<Shake>();

    let orca = world
      .spawn((
        Orca,
        Glide { speed: 1.0, target },
        Transform::from_xyz(0.0, 0.0, 2.0),
        Visibility::Hidden,
      ))
      .id();

    (world, orca)
  }

  #[test]
  fn hunt() {
    #[track_caller]
    fn case(
      ring: i16,
      target: Vec2,
      expected: (Glide, Visibility, usize, usize),
    ) {
      let (mut world, orca) = world(
        Ice {
          ring,
          tiles: [
            (Sea::START, Tile::Cracked),
            (I16Vec2::new(11, 6), Tile::Cracked),
            (I16Vec2::new(12, 6), Tile::Solid),
          ]
          .into(),
          ..default()
        },
        target,
      );

      world.run_system_once(Orca::hunt).unwrap();

      assert_eq!(
        (
          *world.get::<Glide>(orca).unwrap(),
          *world.get::<Visibility>(orca).unwrap(),
          world.resource::<Ice>().count(Tile::Cracked),
          world.query::<&Lifetime>().iter(&world).count(),
        ),
        expected,
      );
    }

    let glide = |speed, x| Glide {
      speed,
      target: Vec2::new(x, 0.0),
    };

    case(1, Vec2::ZERO, (glide(1.0, 0.0), Visibility::Hidden, 2, 0));
    case(
      2,
      Vec2::X * 9.0,
      (glide(1.0, 9.0), Visibility::Inherited, 2, 0),
    );
    case(
      2,
      Vec2::ZERO,
      (glide(34.0, 12.0), Visibility::Inherited, 1, 8),
    );
  }

  #[test]
  fn hunt_wanders_without_cracks() {
    let (mut world, orca) = world(
      Ice {
        ring: 3,
        tiles: [(I16Vec2::new(12, 6), Tile::Solid)].into(),
        ..default()
      },
      Vec2::ZERO,
    );

    world.run_system_once(Orca::hunt).unwrap();

    assert_eq!(
      *world.get::<Glide>(orca).unwrap(),
      Glide {
        speed: 40.0,
        target: Vec2::new(24.0, 0.0),
      },
    );
  }

  #[test]
  fn reset() {
    let (mut world, orca) = world(Ice::default(), Vec2::ZERO);

    world.run_system_once(Orca::reset).unwrap();

    assert_eq!(
      (
        world.get::<Glide>(orca).unwrap().target,
        world.get::<Transform>(orca).unwrap().translation,
        *world.get::<Visibility>(orca).unwrap(),
      ),
      (
        Vec2::new(-146.0, -90.0),
        Vec3::new(-146.0, -90.0, 2.0),
        Visibility::Hidden,
      ),
    );
  }
}
