use super::*;

#[derive(Component)]
#[require(Transient)]
pub(crate) struct Hawk;

impl Hawk {
  const EDGE: Vec2 = Vec2::new(176.0, 100.0);

  const FLAP: f32 = 0.12;

  const JOLT: f32 = 2.0;

  const REACH: f32 = 6.0;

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
}
