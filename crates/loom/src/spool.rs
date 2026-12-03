use super::*;

#[derive(Component)]
pub(crate) struct Spool(pub(crate) Lane);

impl Spool {
  pub(crate) fn show(
    tally: Res<Tally>,
    mut spools: Query<(&Spool, &mut Visibility)>,
  ) {
    for (spool, mut visibility) in &mut spools {
      visibility.set_if_neq(if tally.lanes().any(|lane| lane == spool.0) {
        Visibility::Inherited
      } else {
        Visibility::Hidden
      });
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn show() {
    let mut world = World::new();

    world.insert_resource(Tally {
      rows: 8,
      ..default()
    });

    let spools = Lane::ALL
      .map(|lane| world.spawn((Spool(lane), Visibility::Inherited)).id());

    world.run_system_once(Spool::show).unwrap();

    assert_eq!(
      spools.map(|spool| *world.get::<Visibility>(spool).unwrap()),
      [
        Visibility::Inherited,
        Visibility::Inherited,
        Visibility::Hidden,
        Visibility::Hidden,
      ],
    );
  }
}
