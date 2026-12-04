use super::*;

#[derive(Component)]
pub(crate) struct Paper;

impl Paper {
  pub(crate) const LAYER: f32 = 5.0;

  pub(crate) const REST: Vec2 = Vec2::new(44.0, -3.0);

  pub(crate) fn drift(
    memo: Res<Memo>,
    paper: Single<
      (Entity, &mut Transform, &mut Visibility, Has<Spot>),
      With<Paper>,
    >,
    mut commands: Commands,
  ) {
    let (entity, mut transform, mut visibility, spotted) = paper.into_inner();

    match (memo.swapped(), spotted) {
      (true, false) => {
        commands.entity(entity).insert(Spot("memo"));
      }
      (false, true) => {
        commands.entity(entity).remove::<Spot>();
      }
      _ => {}
    }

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
    fn case(
      memo: Memo,
      spotted: bool,
      expected: (Vec3, Visibility, Option<&str>),
    ) {
      let mut world = World::new();

      world.insert_resource(memo);

      let paper = world
        .spawn((Paper, Transform::default(), Visibility::Hidden))
        .id();

      if spotted {
        world.entity_mut(paper).insert(Spot("foo"));
      }

      world.run_system_once(Paper::drift).unwrap();

      assert_eq!(
        (
          world.get::<Transform>(paper).unwrap().translation,
          *world.get::<Visibility>(paper).unwrap(),
          world.get::<Spot>(paper).map(|spot| spot.0),
        ),
        expected,
      );
    }

    case(
      Memo::default(),
      true,
      (Vec3::ZERO, Visibility::Hidden, None),
    );

    case(
      Memo {
        pending: Some(Order::Fragile),
        ..default()
      },
      false,
      (Vec3::new(44.0, 89.0, 5.0), Visibility::Inherited, None),
    );

    case(
      Memo {
        flash: 1.0,
        issued: 1,
        landed: Some(Order::Swap(Direction::Left, Direction::Up)),
        ..default()
      },
      false,
      (
        Vec3::new(44.0, -3.0, 5.0),
        Visibility::Inherited,
        Some("memo"),
      ),
    );
  }
}
