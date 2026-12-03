use super::*;

#[derive(Component)]
#[require(Transient)]
pub(crate) struct Shot;

impl Shot {
  const BURST: f32 = 0.15;

  pub(crate) const SIZE: Vec2 = Vec2::new(2.0, 6.0);

  const SPEED: f32 = 240.0;

  pub(crate) fn fly(
    drones: Query<(Entity, &Drone, &Transform), Without<Shot>>,
    skin: Res<Skin>,
    time: Res<Time>,
    mut commands: Commands,
    mut progress: ResMut<Progress>,
    mut shots: Query<(Entity, &mut Transform), With<Shot>>,
  ) {
    let reach = (Drone::SIZE + Self::SIZE) / 2.0;

    let mut downed = Vec::<Entity>::new();

    for (shot, mut transform) in &mut shots {
      transform.translation.y += Self::SPEED * time.delta_secs();

      let hit = drones.iter().find(|(entity, _, drone)| {
        !downed.contains(entity)
          && (transform.translation - drone.translation)
            .xy()
            .abs()
            .cmplt(reach)
            .all()
      });

      if let Some((entity, drone, at)) = hit {
        downed.push(entity);
        progress.score += drone.kind().points();
        commands.entity(entity).despawn();
        commands.entity(shot).despawn();

        commands.spawn((
          Lifetime::new(Self::BURST),
          Sprite::from_image(skin.burst.clone()),
          Transform::from_translation(at.translation),
        ));

        commands.spawn(Sound::Pop);
      } else if transform.translation.y > Screen::EDGE {
        commands.entity(shot).despawn();
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, std::time::Duration};

  #[test]
  fn fly() {
    #[track_caller]
    fn case(
      shots: &[f32],
      expected: (Vec<f32>, usize, u32, usize, Vec<Sound>),
    ) {
      let mut world = World::new();

      let mut time = Time::<()>::default();
      time.advance_by(Duration::from_millis(100));

      world.insert_resource(time);
      world.init_resource::<Progress>();
      world.init_resource::<Skin>();

      world.spawn((
        Drone { column: 0, row: 0 },
        Transform::from_xyz(0.0, 50.0, 1.0),
      ));

      for y in shots {
        world.spawn((Shot, Transform::from_xyz(4.0, *y, 0.0)));
      }

      world.run_system_once(Shot::fly).unwrap();

      assert_eq!(
        (
          world
            .query_filtered::<&Transform, With<Shot>>()
            .iter(&world)
            .map(|transform| transform.translation.y)
            .collect::<Vec<f32>>(),
          world.query::<&Drone>().iter(&world).count(),
          world.resource::<Progress>().score,
          world.query::<&Lifetime>().iter(&world).count(),
          world
            .query::<&Sound>()
            .iter(&world)
            .copied()
            .collect::<Vec<Sound>>(),
        ),
        expected,
      );
    }

    case(&[0.0], (vec![24.0], 1, 0, 0, Vec::new()));
    case(&[25.0], (vec![], 0, 30, 1, vec![Sound::Pop]));
    case(&[25.0, 26.0], (vec![50.0], 0, 30, 1, vec![Sound::Pop]));
    case(&[90.0], (vec![], 1, 0, 0, Vec::new()));
  }
}
