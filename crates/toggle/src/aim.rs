use super::*;

#[derive(Component)]
#[require(Transform)]
pub(crate) struct Aim;

impl Aim {
  pub(crate) fn follow(
    hopper: Res<Hopper>,
    lattice: Res<Lattice>,
    mut aim: Single<&mut Transform, With<Aim>>,
  ) {
    aim.translation = lattice.route(hopper.chute).seat().as_vec2().extend(0.0);
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn follow() {
    let mut world = World::new();

    world.init_resource::<Hopper>();
    world.init_resource::<Lattice>();

    let aim = world.spawn(Aim).id();

    world.run_system_once(Aim::follow).unwrap();

    assert_eq!(
      world.get::<Transform>(aim).unwrap().translation,
      Vec3::new(-20.0, -82.0, 0.0),
    );
  }
}
