use super::*;

#[derive(Component)]
pub(crate) struct Leader;

impl Leader {
  const DRAG: f32 = 4.0;

  const FLAP: f32 = 0.14;

  const LIMIT: Vec2 = Vec2::new(148.0, 82.0);

  const REACH: f32 = 24.0;

  const THRUST: f32 = 520.0;

  pub(crate) fn bundle(skin: &Skin) -> impl Bundle {
    let [frame, _] = &skin.leader;

    (
      Leader,
      Animation::new(skin.leader.to_vec(), Self::FLAP),
      Body {
        drag: Self::DRAG,
        ..default()
      },
      Sprite::from_image(frame.clone()),
      Transform::from_xyz(0.0, 0.0, 4.0),
    )
  }

  pub(crate) fn confine(
    leader: Single<(&mut Body, &mut Transform), With<Leader>>,
  ) {
    let (mut body, mut transform) = leader.into_inner();

    let position = transform.translation.xy();

    let beyond = position.abs().cmpgt(Self::LIMIT);

    if beyond.any() {
      body.velocity = Vec2::select(beyond, Vec2::ZERO, body.velocity);

      transform.translation = position
        .clamp(-Self::LIMIT, Self::LIMIT)
        .extend(transform.translation.z);
    }
  }

  pub(crate) fn steer(
    controls: Res<Controls>,
    leader: Single<(&mut Body, &Transform), With<Leader>>,
  ) {
    let (mut body, transform) = leader.into_inner();

    let pull = controls.pointer.map_or(controls.axis, |pointer| {
      (pointer - transform.translation.xy()) / Self::REACH
    });

    body.acceleration = pull.clamp_length_max(1.0) * Self::THRUST;
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  fn world(position: Vec2, velocity: Vec2) -> (World, Entity) {
    let mut world = World::new();

    let leader = world
      .spawn((
        Leader,
        Body {
          velocity,
          ..default()
        },
        Transform::from_translation(position.extend(4.0)),
      ))
      .id();

    (world, leader)
  }

  #[test]
  fn confine() {
    #[track_caller]
    fn case(position: Vec2, expected: (Vec3, Vec2)) {
      let (mut world, leader) = world(position, Vec2::new(10.0, 20.0));

      world.run_system_once(Leader::confine).unwrap();

      assert_eq!(
        (
          world.get::<Transform>(leader).unwrap().translation,
          world.get::<Body>(leader).unwrap().velocity,
        ),
        expected,
      );
    }

    case(
      Vec2::new(5.0, 6.0),
      (Vec3::new(5.0, 6.0, 4.0), Vec2::new(10.0, 20.0)),
    );

    case(
      Vec2::new(200.0, 6.0),
      (Vec3::new(148.0, 6.0, 4.0), Vec2::new(0.0, 20.0)),
    );

    case(
      Vec2::new(5.0, -90.0),
      (Vec3::new(5.0, -82.0, 4.0), Vec2::new(10.0, 0.0)),
    );
  }

  #[test]
  fn steer() {
    #[track_caller]
    fn case(controls: Controls, expected: Vec2) {
      let (mut world, leader) = world(Vec2::new(5.0, 0.0), Vec2::ZERO);

      world.insert_resource(controls);

      world.run_system_once(Leader::steer).unwrap();

      assert_eq!(world.get::<Body>(leader).unwrap().acceleration, expected);
    }

    let axis = |x, y| Controls {
      axis: Vec2::new(x, y),
      ..default()
    };

    let pointer = |x, y| Controls {
      pointer: Some(Vec2::new(x, y)),
      ..default()
    };

    case(Controls::default(), Vec2::ZERO);
    case(axis(-1.0, 0.0), Vec2::new(-520.0, 0.0));
    case(axis(1.0, 1.0), Vec2::new(367.69553, 367.69553));
    case(pointer(17.0, 0.0), Vec2::new(260.0, 0.0));
    case(pointer(5.0, -105.0), Vec2::new(0.0, -520.0));
  }
}
