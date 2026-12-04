use super::*;

#[derive(Debug, Default, PartialEq, Resource)]
pub(crate) struct Pelican {
  pub(crate) spent: bool,
}

impl Pelican {
  pub(crate) const BEAK: Vec2 = Vec2::new(0.0, -4.0);

  pub(crate) const BLINK: f32 = 0.25;

  const CROWN: Vec2 = Vec2::new(0.0, 14.0);

  const FLING: f32 = 420.0;

  pub(crate) const HOME: Vec2 = Vec2::new(0.0, 4.0);

  const SPARKS: u8 = 6;

  const SPOT: &str = "cracked";

  pub(crate) fn alert(
    packages: Query<(&Package, &Transform)>,
    spots: Query<(Entity, &Spot)>,
    mut commands: Commands,
  ) {
    let cracked = packages
      .iter()
      .any(|(package, transform)| package.cracked(transform.translation.xy()));

    let anchor = spots
      .iter()
      .find(|(_, spot)| spot.0 == Self::SPOT)
      .map(|(entity, _)| entity);

    match (cracked, anchor) {
      (true, None) => {
        commands.spawn((
          Spot(Self::SPOT),
          Transform::from_translation(Self::CROWN.extend(0.0)),
        ));
      }
      (false, Some(anchor)) => commands.entity(anchor).despawn(),
      _ => {}
    }
  }

  pub(crate) fn fling(
    controls: Res<Controls>,
    signs: Res<Signs>,
    time: Res<Time<Virtual>>,
    mut commands: Commands,
    mut ledger: ResMut<Ledger>,
    mut packages: Query<(Entity, &mut Package, &Transform)>,
    mut pelican: ResMut<Pelican>,
  ) {
    let dragging = controls.pointer.is_some();

    pelican.spent &= dragging;

    let Some(turn) = controls
      .turn
      .filter(|_| !time.is_paused() && !pelican.spent)
    else {
      return;
    };

    let Some((entity, package)) = packages
      .iter()
      .find(|(_, package, transform)| package.held(transform.translation.xy()))
      .map(|(entity, package, _)| (entity, *package))
    else {
      return;
    };

    commands.spawn(Sound::Jump);

    let ink = if package.passes(turn, *signs) {
      ledger.file(package.kind.points());
      commands.spawn(Sound::Coin);
      package.shape.ink()
    } else {
      ledger.botch();
      commands.spawn(Sound::Hurt);
      Ink::Cherry
    };

    commands.entity(entity).remove::<Package>().insert((
      Flight(ink),
      Glide {
        speed: Self::FLING,
        target: Depot::chute(turn),
      },
    ));

    for (_, mut package, _) in &mut packages {
      package.slot = package.slot.saturating_sub(1);
    }

    pelican.spent = dragging;
  }

  pub(crate) fn stamp(
    controls: Res<Controls>,
    skin: Res<Skin>,
    time: Res<Time<Virtual>>,
    mut commands: Commands,
    mut ledger: ResMut<Ledger>,
    mut packages: Query<(Entity, &mut Package, &Transform)>,
  ) {
    if !controls.tap || time.is_paused() {
      return;
    }

    for (entity, mut package, transform) in &mut packages {
      let position = transform.translation.xy();

      if !package.cracked(position) {
        continue;
      }

      ledger.stamps += 1;
      package.stamped = true;

      commands.entity(entity).insert(package.look(&skin));

      Burst::spawn(&mut commands, position, Ink::Cherry, Self::SPARKS);
      commands.spawn(Sound::Blip);
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, engine::Lifetime};

  fn world(controls: Controls, front: Package, paused: bool) -> World {
    let mut world = World::new();

    world.insert_resource(controls);
    world.init_resource::<Ledger>();
    world.init_resource::<Pelican>();
    world.init_resource::<Signs>();
    world.init_resource::<Skin>();
    world.init_resource::<Time<Virtual>>();

    if paused {
      world.resource_mut::<Time<Virtual>>().pause();
    }

    let position = if front.slot == 0 {
      Pelican::BEAK
    } else {
      Belt::ENTRY
    };

    world.spawn(front.bundle(&Skin::default(), position));

    world
  }

  #[test]
  fn alert() {
    #[track_caller]
    fn case(kind: Kind, expected: &[Vec3]) {
      let mut world = world(
        Controls::default(),
        Package {
          kind: Kind::Fragile,
          shape: Shape::Square,
          slot: 0,
          stamped: false,
        },
        false,
      );

      world.spawn((Spot("foo"), Transform::default()));

      for kind in [Kind::Fragile, Kind::Fragile, kind] {
        world
          .query::<&mut Package>()
          .single_mut(&mut world)
          .unwrap()
          .kind = kind;

        world.run_system_once(Pelican::alert).unwrap();
      }

      assert_eq!(
        world
          .query::<(&Spot, &Transform)>()
          .iter(&world)
          .filter(|(spot, _)| spot.0 == "cracked")
          .map(|(_, transform)| transform.translation)
          .collect::<Vec<Vec3>>(),
        expected,
      );
    }

    case(Kind::Fragile, &[Vec3::new(0.0, 14.0, 0.0)]);
    case(Kind::Plain, &[]);
  }

  #[test]
  fn fling() {
    #[track_caller]
    fn case(
      turn: Option<Direction>,
      front: (Kind, u8, bool),
      paused: bool,
      expected: (Ledger, Vec<(Ink, Vec2)>, Vec<u8>),
      sounds: &[Sound],
    ) {
      let (kind, slot, stamped) = front;

      let mut world = world(
        Controls { turn, ..default() },
        Package {
          kind,
          shape: Shape::Square,
          slot,
          stamped,
        },
        paused,
      );

      world.spawn(
        Package {
          kind: Kind::Plain,
          shape: Shape::Circle,
          slot: slot + 1,
          stamped: false,
        }
        .bundle(&Skin::default(), Belt::END),
      );

      world.run_system_once(Pelican::fling).unwrap();

      let flights = world
        .query::<(&Flight, &Glide)>()
        .iter(&world)
        .map(|(flight, glide)| (flight.0, glide.target))
        .collect::<Vec<(Ink, Vec2)>>();

      let mut slots = world
        .query::<&Package>()
        .iter(&world)
        .map(|package| package.slot)
        .collect::<Vec<u8>>();

      slots.sort_unstable();

      let played = world
        .query::<&Sound>()
        .iter(&world)
        .copied()
        .collect::<Vec<Sound>>();

      assert_eq!(
        (
          (*world.resource::<Ledger>(), flights, slots),
          played.as_slice(),
        ),
        (expected, sounds),
      );
    }

    let (left, right) = (Some(Direction::Left), Some(Direction::Right));

    let idle = (Ledger::default(), Vec::new(), vec![0, 1]);

    let filed = |score| Ledger {
      score,
      sorted: 1,
      streak: 1,
      ..default()
    };

    let botched = Ledger {
      errors: 1,
      ..default()
    };

    case(None, (Kind::Plain, 0, false), false, idle.clone(), &[]);
    case(right, (Kind::Plain, 0, false), true, idle, &[]);

    case(
      right,
      (Kind::Plain, 1, false),
      false,
      (Ledger::default(), Vec::new(), vec![1, 2]),
      &[],
    );

    case(
      right,
      (Kind::Plain, 0, false),
      false,
      (
        filed(10),
        vec![(Ink::Gold, Vec2::new(136.0, -4.0))],
        vec![0],
      ),
      &[Sound::Jump, Sound::Coin],
    );

    case(
      left,
      (Kind::Plain, 0, false),
      false,
      (
        botched,
        vec![(Ink::Cherry, Vec2::new(-136.0, -4.0))],
        vec![0],
      ),
      &[Sound::Jump, Sound::Hurt],
    );

    case(
      right,
      (Kind::Fragile, 0, false),
      false,
      (
        botched,
        vec![(Ink::Cherry, Vec2::new(136.0, -4.0))],
        vec![0],
      ),
      &[Sound::Jump, Sound::Hurt],
    );

    case(
      right,
      (Kind::Fragile, 0, true),
      false,
      (
        filed(20),
        vec![(Ink::Gold, Vec2::new(136.0, -4.0))],
        vec![0],
      ),
      &[Sound::Jump, Sound::Coin],
    );

    case(
      left,
      (Kind::Ticking, 0, false),
      false,
      (
        filed(20),
        vec![(Ink::Gold, Vec2::new(-136.0, -4.0))],
        vec![0],
      ),
      &[Sound::Jump, Sound::Coin],
    );
  }

  #[test]
  fn fling_once_per_swipe() {
    #[track_caller]
    fn case(pointer: Option<Vec2>, spent: bool, expected: (u32, bool)) {
      let mut world = world(
        Controls {
          pointer,
          turn: Some(Direction::Right),
          ..default()
        },
        Package {
          kind: Kind::Plain,
          shape: Shape::Square,
          slot: 0,
          stamped: false,
        },
        false,
      );

      world.insert_resource(Pelican { spent });

      world.run_system_once(Pelican::fling).unwrap();

      assert_eq!(
        (
          world.resource::<Ledger>().sorted,
          world.resource::<Pelican>().spent,
        ),
        expected,
      );
    }

    case(Some(Vec2::ZERO), false, (1, true));
    case(Some(Vec2::ZERO), true, (0, true));
    case(None, true, (1, false));
  }

  #[test]
  fn stamp() {
    #[track_caller]
    fn case(
      tap: bool,
      front: (Kind, u8),
      paused: bool,
      expected: (bool, u32, usize, &[Sound]),
    ) {
      let mut world = world(
        Controls { tap, ..default() },
        Package {
          kind: front.0,
          shape: Shape::Square,
          slot: front.1,
          stamped: false,
        },
        paused,
      );

      world.run_system_once(Pelican::stamp).unwrap();

      let sparks = world.query::<&Lifetime>().iter(&world).count();

      let sounds = world
        .query::<&Sound>()
        .iter(&world)
        .copied()
        .collect::<Vec<Sound>>();

      assert_eq!(
        (
          world.query::<&Package>().single(&world).unwrap().stamped,
          world.resource::<Ledger>().stamps,
          sparks,
          sounds.as_slice(),
        ),
        expected,
      );
    }

    case(false, (Kind::Fragile, 0), false, (false, 0, 0, &[]));
    case(true, (Kind::Fragile, 0), true, (false, 0, 0, &[]));
    case(true, (Kind::Fragile, 1), false, (false, 0, 0, &[]));
    case(true, (Kind::Plain, 0), false, (false, 0, 0, &[]));
    case(
      true,
      (Kind::Fragile, 0),
      false,
      (true, 1, 6, &[Sound::Blip]),
    );
  }
}
