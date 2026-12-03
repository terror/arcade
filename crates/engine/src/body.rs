use super::*;

#[derive(Clone, Copy, Component, Debug, Default, PartialEq)]
#[require(Transform)]
pub struct Body {
  pub acceleration: Vec2,
  pub drag: f32,
  pub velocity: Vec2,
}

impl Body {
  pub(crate) fn step(
    time: Res<Time>,
    mut bodies: Query<(&mut Body, &mut Transform)>,
  ) {
    let delta = time.delta_secs();

    for (mut body, mut transform) in &mut bodies {
      let velocity = (body.velocity + body.acceleration * delta)
        * (1.0 - body.drag * delta).max(0.0);

      body.velocity = velocity;
      transform.translation += (velocity * delta).extend(0.0);
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn step() {
    let mut world = World::new();

    let mut time = Time::<()>::default();
    time.advance_by(Duration::from_millis(500));

    world.insert_resource(time);

    let body = world
      .spawn(Body {
        acceleration: Vec2::new(0.0, -10.0),
        drag: 0.5,
        velocity: Vec2::new(4.0, 0.0),
      })
      .id();

    world.run_system_once(Body::step).unwrap();

    assert_eq!(
      (
        world.get::<Body>(body).unwrap().velocity,
        world.get::<Transform>(body).unwrap().translation,
      ),
      (Vec2::new(3.0, -3.75), Vec3::new(1.5, -1.875, 0.0)),
    );
  }
}
