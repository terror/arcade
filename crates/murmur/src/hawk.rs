use super::*;

#[derive(Component)]
#[require(Transient)]
pub(crate) struct Hawk;

impl Hawk {
  const EDGE: Vec2 = Vec2::new(176.0, 100.0);

  const FLAP: f32 = 0.12;

  const JOLT: f32 = 2.0;

  const NEAR: f32 = 64.0;

  const REACH: f32 = 6.0;

  const WIDE: f32 = 24.0;

  pub(crate) fn bundle(
    skin: &Skin,
    origin: Vec2,
    velocity: Vec2,
  ) -> impl Bundle {
    let [frame, _] = &skin.hawk;

    (
      Hawk,
      Animation::new(skin.hawk.to_vec(), Self::FLAP),
      Body {
        velocity,
        ..default()
      },
      Sprite {
        flip_x: velocity.x < 0.0,
        image: frame.clone(),
        ..default()
      },
      Transform::from_translation(origin.extend(5.0)),
    )
  }

  pub(crate) fn hunt(
    hawks: Query<(Entity, &Transform), With<Hawk>>,
    prey: Query<(Entity, &Transform), With<Starling>>,
    mut commands: Commands,
    mut shake: ResMut<Shake>,
  ) {
    let mut eaten = Vec::<Entity>::new();

    for (hawk, at) in &hawks {
      let position = at.translation.xy();

      if position.abs().cmpgt(Self::EDGE).any() {
        commands.entity(hawk).despawn();
        continue;
      }

      for (bird, perch) in &prey {
        let spot = perch.translation.xy();

        if !eaten.contains(&bird) && spot.distance(position) < Self::REACH {
          eaten.push(bird);
          commands.entity(bird).despawn();
          Burst::spawn(&mut commands, spot, Ink::Bone, 4);
          shake.jolt(Self::JOLT);
          commands.spawn(Sound::Hurt);
        }
      }
    }
  }

  pub(crate) fn loom(
    flock: Query<&Transform, With<Starling>>,
    hawks: Query<(Entity, &Body, &Transform, Has<Spot>), With<Hawk>>,
    scatter: Res<Scatter>,
    mut commands: Commands,
  ) {
    let center =
      Starling::mean(flock.iter().map(|transform| transform.translation.xy()))
        .filter(|_| scatter.cooldown.is_finished());

    for (hawk, body, transform, spotted) in &hawks {
      let near = center.is_some_and(|center| {
        let gap = center - transform.translation.xy();

        let heading = body.velocity.normalize_or_zero();

        let ahead = gap.dot(heading);

        ahead > 0.0
          && ahead <= Self::NEAR
          && gap.perp_dot(heading).abs() <= Self::WIDE
      });

      if near && !spotted {
        commands.entity(hawk).insert(Spot("hawk"));
      } else if spotted && !near {
        commands.entity(hawk).remove::<Spot>();
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, engine::Lifetime};

  #[test]
  fn hunt() {
    #[track_caller]
    fn case(
      hawks: &[f32],
      prey: &[f32],
      expected: (usize, Vec<f32>, usize),
      cues: &[Sound],
    ) {
      let mut world = World::new();

      world.init_resource::<Shake>();

      for x in hawks {
        world.spawn(Hawk::bundle(
          &Skin::default(),
          Vec2::new(*x, 0.0),
          Vec2::ZERO,
        ));
      }

      for x in prey {
        world.spawn((Starling, Transform::from_xyz(*x, 0.0, 0.0)));
      }

      world.run_system_once(Hawk::hunt).unwrap();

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
          world.query::<&Hawk>().iter(&world).count(),
          world
            .query_filtered::<&Transform, With<Starling>>()
            .iter(&world)
            .map(|transform| transform.translation.x)
            .collect::<Vec<f32>>(),
          world.query::<&Lifetime>().iter(&world).count(),
        ),
        expected,
      );
    }

    case(&[0.0], &[5.0, 20.0], (1, vec![20.0], 4), &[Sound::Hurt]);
    case(&[0.0, 2.0], &[5.0], (2, vec![], 4), &[Sound::Hurt]);
    case(&[180.0], &[180.0], (0, vec![180.0], 0), &[]);
  }

  #[test]
  fn loom() {
    #[track_caller]
    fn case(
      position: (f32, f32),
      velocity: Vec2,
      ready: bool,
      spotted: bool,
      expected: Option<&str>,
    ) {
      let mut world = World::new();

      let mut scatter = Scatter::default();

      if !ready {
        scatter.cooldown.reset();
      }

      world.insert_resource(scatter);

      world.spawn((Starling, Transform::default()));

      let hawk = world
        .spawn(Hawk::bundle(
          &Skin::default(),
          Vec2::new(position.0, position.1),
          velocity,
        ))
        .id();

      if spotted {
        world.entity_mut(hawk).insert(Spot("foo"));
      }

      world.run_system_once(Hawk::loom).unwrap();

      assert_eq!(world.get::<Spot>(hawk).map(|spot| spot.0), expected);
    }

    case((-60.0, 0.0), Vec2::X, true, false, Some("hawk"));
    case((-60.0, 0.0), Vec2::X, true, true, Some("foo"));
    case((-70.0, 0.0), Vec2::X, true, true, None);
    case((-60.0, 0.0), Vec2::NEG_X, true, true, None);
    case((-60.0, 30.0), Vec2::X, true, true, None);
    case((-60.0, 0.0), Vec2::X, false, true, None);
  }
}
