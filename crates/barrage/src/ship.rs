use super::*;

#[derive(Component)]
pub(crate) struct Ship;

impl Ship {
  const LIMIT: f32 = (Sky::WIDTH - Self::SIZE.x) / 2.0;

  pub(crate) const SIZE: Vec2 = Vec2::new(14.0, 10.0);

  const SPEED: f32 = 170.0;

  pub(crate) const Y: i16 = -90;

  pub(crate) fn fire(
    controls: Res<Controls>,
    ship: Single<&Transform, With<Ship>>,
    skin: Res<Skin>,
    time: Res<Time>,
    mut commands: Commands,
    mut reload: ResMut<Reload>,
  ) {
    reload.0.tick(time.delta());

    if controls.held && reload.0.is_finished() {
      reload.0.reset();

      commands.spawn((
        Shot,
        Sprite::from_image(skin.shot.clone()),
        Transform::from_translation(
          ship.translation
            + Vec3::Y * f32::midpoint(Self::SIZE.y, Shot::SIZE.y),
        ),
      ));

      commands.spawn(Sound::Zap);
    }
  }

  pub(crate) fn steer(
    controls: Res<Controls>,
    ship: Single<&mut Transform, With<Ship>>,
    time: Res<Time>,
  ) {
    let mut transform = ship.into_inner();

    let step = Self::SPEED * time.delta_secs();

    let current = transform.translation.x;

    let target = controls
      .pointer
      .map_or(current + controls.axis.x * step, |pointer| pointer.x);

    transform.translation.x =
      engine::approach(current, target, step, Self::LIMIT);
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, std::time::Duration};

  fn world(controls: Controls) -> (World, Entity) {
    let mut world = World::new();

    let mut time = Time::<()>::default();
    time.advance_by(Duration::from_millis(100));

    world.insert_resource(controls);
    world.insert_resource(time);
    world.init_resource::<Reload>();
    world.init_resource::<Skin>();

    let ship = world
      .spawn((Ship, Transform::from_xyz(5.0, -90.0, 2.0)))
      .id();

    (world, ship)
  }

  #[test]
  fn fire() {
    #[track_caller]
    fn case(held: bool, expected: (Vec<Vec3>, Vec<Sound>)) {
      let (mut world, _) = world(Controls { held, ..default() });

      for _ in 0..2 {
        world.run_system_once(Ship::fire).unwrap();
      }

      assert_eq!(
        (
          world
            .query_filtered::<&Transform, With<Shot>>()
            .iter(&world)
            .map(|transform| transform.translation)
            .collect::<Vec<Vec3>>(),
          world
            .query::<&Sound>()
            .iter(&world)
            .copied()
            .collect::<Vec<Sound>>(),
        ),
        expected,
      );
    }

    case(false, (Vec::new(), Vec::new()));
    case(true, (vec![Vec3::new(5.0, -82.0, 2.0)], vec![Sound::Zap]));
  }

  #[test]
  fn steer() {
    #[track_caller]
    fn case(controls: Controls, expected: f32) {
      let (mut world, ship) = world(controls);

      world.run_system_once(Ship::steer).unwrap();

      assert_eq!(
        world.get::<Transform>(ship).unwrap().translation.x,
        expected,
      );
    }

    case(
      Controls {
        axis: Vec2::new(-1.0, 0.0),
        ..default()
      },
      -12.0,
    );

    case(
      Controls {
        pointer: Some(Vec2::new(10.0, 0.0)),
        ..default()
      },
      10.0,
    );
  }
}
