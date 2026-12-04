use super::*;

#[derive(Component)]
#[require(Transform)]
pub(crate) struct Crown;

impl Crown {
  pub(crate) fn follow(
    tower: Res<Tower>,
    waiter: Single<&Transform, With<Waiter>>,
    mut crown: Single<&mut Transform, (With<Crown>, Without<Waiter>)>,
  ) {
    crown.translation = tower.top(Waiter::pivot(&waiter)).extend(0.0);
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn follow() {
    let mut world = World::new();

    world.insert_resource(Tower {
      lean: 0.0,
      ..default()
    });

    world.spawn((Waiter::default(), Transform::from_xyz(7.0, Waiter::Y, 2.0)));

    let crown = world.spawn(Crown).id();

    world.run_system_once(Crown::follow).unwrap();

    assert_eq!(
      world.get::<Transform>(crown).unwrap().translation,
      Vec3::new(7.0, -46.0, 0.0),
    );
  }
}
