use super::*;

#[derive(Component)]
#[require(Transient)]
pub(crate) struct Stray;

impl Stray {
  const FLAP: f32 = 0.3;

  pub(crate) const OPENING: [Vec2; 2] =
    [Vec2::new(-96.0, 48.0), Vec2::new(96.0, -48.0)];

  const RANGE: Vec2 = Vec2::new(130.0, 70.0);

  const REACH: f32 = 10.0;

  const WAITING: usize = 3;

  pub(crate) fn arrive(
    flock: Query<(), With<Starling>>,
    skin: Res<Skin>,
    strays: Query<(), With<Stray>>,
    time: Res<Time>,
    mut clock: ResMut<Clock>,
    mut commands: Commands,
    mut rng: ResMut<Rng>,
  ) {
    if !clock.stray.tick(time.delta()).just_finished()
      || strays.iter().count() >= Self::WAITING
      || flock.iter().count() + strays.iter().count() >= Starling::LIMIT
    {
      return;
    }

    let position =
      (Vec2::new(rng.roll(), rng.roll()) * 2.0 - 1.0) * Self::RANGE;

    commands.spawn(Self::bundle(&skin, position));
  }

  pub(crate) fn bundle(skin: &Skin, position: Vec2) -> impl Bundle {
    let [frame, _] = &skin.stray;

    (
      Stray,
      Animation::new(skin.stray.to_vec(), Self::FLAP),
      Sprite::from_image(frame.clone()),
      Spot("stray"),
      Transform::from_translation(position.extend(2.0)),
    )
  }

  pub(crate) fn recruit(
    flock: Query<&Transform, With<Starling>>,
    leader: Single<&Transform, With<Leader>>,
    skin: Res<Skin>,
    strays: Query<(Entity, &Transform), With<Stray>>,
    mut commands: Commands,
    mut round: ResMut<Round>,
  ) {
    for (stray, perch) in &strays {
      let position = perch.translation.xy();

      if flock
        .iter()
        .chain([*leader])
        .any(|bird| bird.translation.xy().distance(position) < Self::REACH)
      {
        commands.entity(stray).despawn();
        commands.spawn(Starling::bundle(&skin, position));
        Burst::spawn(&mut commands, position, Ink::Gold, 4);
        commands.spawn(Sound::Chime);
        round.recruits += 1;
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, engine::Lifetime};

  #[test]
  fn arrive() {
    #[track_caller]
    fn case(elapsed: u64, strays: usize, flock: usize, expected: Vec<Vec2>) {
      let mut world = World::new();

      let mut time = Time::<()>::default();
      time.advance_by(Duration::from_millis(elapsed));

      world.insert_resource(Rng::new(1));
      world.insert_resource(time);
      world.init_resource::<Clock>();
      world.init_resource::<Skin>();

      for _ in 0..flock {
        world.spawn(Starling);
      }

      for _ in 0..strays {
        world.spawn((Stray, Transform::default()));
      }

      world.run_system_once(Stray::arrive).unwrap();

      assert_eq!(
        world
          .query_filtered::<&Transform, With<Stray>>()
          .iter(&world)
          .map(|transform| transform.translation.xy())
          .skip(strays)
          .collect::<Vec<Vec2>>(),
        expected,
      );
    }

    case(2000, 0, 0, vec![]);
    case(3000, 2, 37, vec![Vec2::new(-129.98413, -67.79541)]);
    case(3000, 3, 0, vec![]);
    case(3000, 2, 38, vec![]);
  }

  #[test]
  fn recruit() {
    #[track_caller]
    fn case(
      leader: f32,
      flock: &[f32],
      expected: (usize, usize, u32, usize),
      cues: &[Sound],
    ) {
      let mut world = World::new();

      world.init_resource::<Round>();
      world.init_resource::<Skin>();
      world.spawn((Leader, Transform::from_xyz(leader, 0.0, 0.0)));
      world.spawn((Stray, Transform::from_xyz(50.0, 0.0, 0.0)));

      for x in flock {
        world.spawn((Starling, Transform::from_xyz(*x, 0.0, 0.0)));
      }

      world.run_system_once(Stray::recruit).unwrap();

      assert_eq!(
        world
          .query::<&Sound>()
          .iter(&world)
          .copied()
          .collect::<Vec<Sound>>(),
        cues,
      );

      assert_eq!(
        (
          world.query::<&Starling>().iter(&world).count(),
          world.query::<&Stray>().iter(&world).count(),
          world.resource::<Round>().recruits,
          world.query::<&Lifetime>().iter(&world).count(),
        ),
        expected,
      );
    }

    case(0.0, &[], (0, 1, 0, 0), &[]);
    case(45.0, &[], (1, 0, 1, 4), &[Sound::Chime]);
    case(0.0, &[20.0, 58.0], (3, 0, 1, 4), &[Sound::Chime]);
  }
}
