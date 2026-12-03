use super::*;

#[derive(Component)]
pub(crate) struct Paper;

impl Paper {
  pub(crate) const LAYER: f32 = 5.0;

  pub(crate) const REST: Vec2 = Vec2::new(44.0, -3.0);

  pub(crate) fn drift(
    memo: Res<Memo>,
    paper: Single<(&mut Transform, &mut Visibility), With<Paper>>,
  ) {
    let (mut transform, mut visibility) = paper.into_inner();

    if let Some(position) = memo.position() {
      transform.translation = position.round().extend(Self::LAYER);
      visibility.set_if_neq(Visibility::Inherited);
    } else {
      visibility.set_if_neq(Visibility::Hidden);
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn drift() {
    #[track_caller]
    fn case(memo: Memo, expected: (Vec3, Visibility)) {
      let mut world = World::new();

      world.insert_resource(memo);

      let paper = world
        .spawn((Paper, Transform::default(), Visibility::Hidden))
        .id();

      world.run_system_once(Paper::drift).unwrap();

      assert_eq!(
        (
          world.get::<Transform>(paper).unwrap().translation,
          *world.get::<Visibility>(paper).unwrap(),
        ),
        expected,
      );
    }

    case(Memo::default(), (Vec3::ZERO, Visibility::Hidden));

    case(
      Memo {
        pending: Some(Order::Fragile),
        ..default()
      },
      (Vec3::new(44.0, 89.0, 5.0), Visibility::Inherited),
    );
  }
}
