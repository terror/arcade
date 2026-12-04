use super::*;

#[derive(Component)]
#[require(Transform)]
pub(crate) struct Hint;

impl Hint {
  pub(crate) fn seek(
    cursor: Res<Cursor>,
    hint: Single<(Entity, &mut Transform, Has<Spot>), With<Hint>>,
    mirrors: Res<Mirrors>,
    plants: Query<(&Plot, &Plant)>,
    mut commands: Commands,
  ) {
    let (entity, mut transform, spotted) = hint.into_inner();

    let seedlings = plants
      .iter()
      .filter(|(_, plant)| plant.kind.sunny())
      .map(|(plot, _)| plot.0)
      .collect::<Vec<I16Vec2>>();

    let dark = !seedlings.is_empty()
      && !seedlings.iter().any(|cell| mirrors.beam().lights(*cell));

    let mirror = mirrors
      .cells()
      .filter(|mirror| {
        dark
          && mirrors
            .glimpse(*mirror)
            .is_some_and(|beam| seedlings.iter().any(|cell| beam.lights(*cell)))
      })
      .min_by_key(|mirror| {
        let gap = (*mirror - cursor.0).abs();
        (gap.x + gap.y, mirror.x, mirror.y)
      });

    if let Some(mirror) = mirror {
      transform.translation = House::GRID.center(mirror).as_vec2().extend(0.0);

      if !spotted {
        commands.entity(entity).insert(Spot("mirror"));
      }
    } else if spotted {
      commands.entity(entity).remove::<Spot>();
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn seek() {
    #[track_caller]
    fn case(
      cursor: (i16, i16),
      plants: &[(Kind, (i16, i16))],
      spotted: bool,
      expected: (bool, Vec3),
    ) {
      let mut world = World::new();

      world.insert_resource(Cursor(I16Vec2::new(cursor.0, cursor.1)));
      world.init_resource::<Mirrors>();

      for (kind, (column, row)) in plants {
        world
          .spawn((Plant::new(*kind, 12.0), Plot(I16Vec2::new(*column, *row))));
      }

      let hint = world.spawn(Hint).id();

      if spotted {
        world.entity_mut(hint).insert(Spot("mirror"));
      }

      world.run_system_once(Hint::seek).unwrap();

      assert_eq!(
        (
          world.get::<Spot>(hint).is_some(),
          world.get::<Transform>(hint).unwrap().translation,
        ),
        expected,
      );
    }

    let entry = Vec3::new(-132.0, 12.0, 0.0);

    let far = Vec3::new(-12.0, 60.0, 0.0);

    let seedling = |column, row| (Kind::Seedling, (column, row));

    case((0, 4), &[seedling(3, 2)], false, (true, entry));
    case((9, 0), &[seedling(3, 2)], true, (true, entry));
    case((0, 4), &[seedling(7, 5)], false, (true, far));
    case((0, 4), &[seedling(4, 5)], true, (false, Vec3::ZERO));
    case(
      (0, 4),
      &[seedling(3, 2), seedling(4, 5)],
      true,
      (false, Vec3::ZERO),
    );
    case(
      (0, 4),
      &[(Kind::Mushroom, (3, 2))],
      true,
      (false, Vec3::ZERO),
    );
    case((0, 4), &[], false, (false, Vec3::ZERO));
  }
}
