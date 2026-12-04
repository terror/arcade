use super::*;

#[derive(Clone, Copy, Component, Debug, PartialEq)]
pub(crate) struct Pest {
  pub(crate) age: f32,
  pub(crate) kind: Kind,
  pub(crate) velocity: Vec2,
}

impl Pest {
  const BLAST: f32 = 70.0;

  const FLUTTER: f32 = 5.0;

  const JOLT: f32 = 5.0;

  const KNOCK: f32 = 170.0;

  pub(crate) fn bundle(kind: Kind, point: Vec2, skin: &Skin) -> impl Bundle {
    let frames = skin.frames(kind);

    (
      Self::new(kind),
      kind.spot(),
      Sprite::from_image(frames.first().cloned().unwrap_or_default()),
      Animation::new(frames, kind.beat()),
      Transform::from_translation(point.extend(4.0)),
    )
  }

  pub(crate) fn fly(
    round: Res<Round>,
    runner: Single<&Transform, (With<Kid>, Without<Pest>)>,
    time: Res<Time>,
    mut pests: Query<(&mut Pest, &mut Transform)>,
  ) {
    let delta = time.delta_secs();

    let target = runner.translation.truncate();

    for (mut pest, mut transform) in &mut pests {
      let kind = pest.kind;

      let position = transform.translation.truncate();

      pest.age += delta;

      let heading =
        Vec2::from_angle(kind.weave() * (pest.age * Self::FLUTTER).sin())
          .rotate((target - position).normalize_or_zero());

      pest.velocity = (pest.velocity
        + heading * kind.speed(round.stage()) * kind.drag() * delta)
        * (1.0 - kind.drag() * delta).max(0.0);

      let position =
        (position + pest.velocity * delta).clamp(-Yard::EDGE, Yard::EDGE);

      transform.translation = position.extend(transform.translation.z);
    }
  }

  pub(crate) fn new(kind: Kind) -> Self {
    Self {
      age: 0.0,
      kind,
      velocity: Vec2::ZERO,
    }
  }

  pub(crate) fn sting(
    kid: Single<&Transform, With<Kid>>,
    time: Res<Time>,
    mut commands: Commands,
    mut pests: Query<(Entity, &mut Pest, &Transform)>,
    mut round: ResMut<Round>,
    mut shake: ResMut<Shake>,
  ) {
    round.guard = (round.guard - time.delta_secs()).max(0.0);

    if round.guard > 0.0 {
      return;
    }

    let origin = kid.translation.truncate();

    let Some(stinger) = pests.iter().find_map(|(entity, pest, transform)| {
      (transform.translation.truncate().distance(origin)
        <= Kid::RADIUS + pest.kind.radius())
      .then_some(entity)
    }) else {
      return;
    };

    commands.entity(stinger).despawn();
    commands.spawn(Sound::Hurt);

    Burst::spawn(&mut commands, origin, Ink::Cherry, 10);

    round.combo = 0;
    round.guard = Round::GUARD;
    round.hearts = round.hearts.saturating_sub(1);

    shake.jolt(Self::JOLT);

    for (_, mut pest, transform) in &mut pests {
      let offset = transform.translation.truncate() - origin;

      if offset.length() <= Self::BLAST {
        pest.velocity = offset.normalize_or(Vec2::X) * Self::KNOCK;
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, std::time::Duration};

  fn world(elapsed: u64, round: Round) -> World {
    let mut world = World::new();

    let mut time = Time::<()>::default();
    time.advance_by(Duration::from_millis(elapsed));

    world.insert_resource(round);
    world.insert_resource(time);
    world.init_resource::<Shake>();

    world.spawn((Kid::default(), Transform::from_xyz(0.0, 10.0, 3.0)));

    world
  }

  #[test]
  fn bundle() {
    let mut world = World::new();

    let pest = world
      .spawn(Pest::bundle(
        Kind::Husk,
        Vec2::new(1.0, 2.0),
        &Skin::default(),
      ))
      .id();

    assert_eq!(
      (
        world.get::<Pest>(pest),
        world.get::<Transform>(pest).unwrap().translation,
        world.get::<Animation>(pest).is_some(),
        world.get::<Spot>(pest).map(|spot| spot.0),
      ),
      (
        Some(&Pest::new(Kind::Husk)),
        Vec3::new(1.0, 2.0, 4.0),
        true,
        Some("husk"),
      ),
    );
  }

  #[test]
  fn fly() {
    #[track_caller]
    fn case(kind: Kind, x: f32, squashed: u32, expected: (Vec2, Vec3)) {
      let mut world = world(
        100,
        Round {
          squashed,
          ..default()
        },
      );

      let pest = world
        .spawn((Pest::new(kind), Transform::from_xyz(x, 10.0, 4.0)))
        .id();

      world.run_system_once(Pest::fly).unwrap();

      assert_eq!(
        (
          world.get::<Pest>(pest).unwrap().velocity,
          world.get::<Transform>(pest).unwrap().translation,
        ),
        expected,
      );
    }

    case(
      Kind::Husk,
      100.0,
      0,
      (Vec2::new(-1.62, 0.0), Vec3::new(99.838, 10.0, 4.0)),
    );
    case(
      Kind::Husk,
      -100.0,
      20,
      (Vec2::new(1.98, 0.0), Vec3::new(-99.802, 10.0, 4.0)),
    );
    case(
      Kind::Husk,
      -152.5,
      0,
      (Vec2::new(1.62, 0.0), Vec3::new(-152.0, 10.0, 4.0)),
    );
    case(
      Kind::Wasp,
      100.0,
      0,
      (
        Vec2::new(-5.235_658_6, -1.549_027_8),
        Vec3::new(99.476_43, 9.845_098, 4.0),
      ),
    );
  }

  #[test]
  fn sting() {
    #[track_caller]
    fn case(
      guard: f32,
      x: f32,
      expected: (Round, bool, Vec2, Vec2, usize, &[Sound]),
    ) {
      let mut world = world(
        100,
        Round {
          combo: 2,
          guard,
          ..default()
        },
      );

      let [stinger, near, far] = [x, 40.0, 90.0].map(|x| {
        world
          .spawn((Pest::new(Kind::Wasp), Transform::from_xyz(x, 10.0, 4.0)))
          .id()
      });

      world.run_system_once(Pest::sting).unwrap();

      let sparks = world.query::<&Lifetime>().iter(&world).count();

      let sounds = world
        .query::<&Sound>()
        .iter(&world)
        .copied()
        .collect::<Vec<Sound>>();

      assert_eq!(
        (
          *world.resource::<Round>(),
          world.get_entity(stinger).is_ok(),
          world.get::<Pest>(near).unwrap().velocity,
          world.get::<Pest>(far).unwrap().velocity,
          sparks,
          sounds.as_slice(),
        ),
        expected,
      );
    }

    let round = |combo: u32, guard: f32, hearts: u8| Round {
      combo,
      guard,
      hearts,
      ..default()
    };

    case(
      0.5,
      9.0,
      (round(2, 0.4, 3), true, Vec2::ZERO, Vec2::ZERO, 0, &[]),
    );
    case(
      0.0,
      10.0,
      (round(2, 0.0, 3), true, Vec2::ZERO, Vec2::ZERO, 0, &[]),
    );
    case(
      0.0,
      9.0,
      (
        round(0, 1.2, 2),
        false,
        Vec2::new(170.0, 0.0),
        Vec2::ZERO,
        10,
        &[Sound::Hurt],
      ),
    );
  }
}
