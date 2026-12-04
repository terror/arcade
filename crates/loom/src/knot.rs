use super::*;

#[derive(Clone, Copy, Component, Debug, Default, PartialEq)]
pub(crate) struct Knot {
  pub(crate) open: bool,
  pub(crate) turn: f32,
}

impl Knot {
  const GAP: f32 = 12.0;

  const SPAN: f32 = 3.0;

  const SPARKS: u8 = 12;

  const SPREAD: f32 = 12.0;

  const START: u32 = 16;

  pub(crate) fn claim(
    controls: Res<Controls>,
    time: Res<Time<Virtual>>,
    warp: Res<Warp>,
    mut commands: Commands,
    mut knot: Single<&mut Knot>,
    mut rng: ResMut<Rng>,
    mut tally: ResMut<Tally>,
  ) {
    if !controls.tap || time.is_paused() || !knot.open {
      return;
    }

    knot.shut(warp.beat, &mut rng);
    tally.untie();

    commands.spawn(Sound::Chime);

    Burst::spawn(&mut commands, Bench::CENTER, Ink::Gold, Self::SPARKS);
  }

  pub(crate) fn pulse(
    knot: Single<(Entity, &mut Knot, &mut Visibility)>,
    tally: Res<Tally>,
    warp: Res<Warp>,
    mut commands: Commands,
    mut rng: ResMut<Rng>,
  ) {
    let (entity, mut knot, mut visibility) = knot.into_inner();

    if warp.beat >= knot.turn {
      if knot.open {
        knot.shut(warp.beat, &mut rng);
      } else if tally.rows >= Self::START {
        *knot = Self {
          open: true,
          turn: warp.beat + Self::SPAN,
        };
      }
    }

    let changed = visibility.set_if_neq(if knot.open {
      Visibility::Inherited
    } else {
      Visibility::Hidden
    });

    if changed && knot.open {
      commands.entity(entity).insert(Spot("knot"));
    } else if changed {
      commands.entity(entity).remove::<Spot>();
    }
  }

  fn shut(&mut self, beat: f32, rng: &mut Rng) {
    *self = Self {
      open: false,
      turn: beat + Self::GAP + Self::SPREAD * rng.roll(),
    };
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, engine::Lifetime};

  fn world(knot: Knot, tally: Tally) -> (World, Entity) {
    let mut world = World::new();

    world.insert_resource(Rng::new(0));
    world.insert_resource(tally);
    world.insert_resource(Warp {
      beat: 40.0,
      ..default()
    });
    world.init_resource::<Time<Virtual>>();

    let knot = world.spawn((knot, Visibility::Hidden)).id();

    (world, knot)
  }

  #[test]
  fn claim() {
    #[track_caller]
    fn case(
      tap: bool,
      paused: bool,
      open: bool,
      expected: (bool, u32, u8, usize, &[Sound]),
    ) {
      let (mut world, knot) = world(
        Knot { open, turn: 41.0 },
        Tally {
          tangles: 2,
          ..default()
        },
      );

      if paused {
        world.resource_mut::<Time<Virtual>>().pause();
      }

      world.insert_resource(Controls { tap, ..default() });

      world.run_system_once(Knot::claim).unwrap();

      let tally = *world.resource::<Tally>();

      let sounds = world
        .query::<&Sound>()
        .iter(&world)
        .copied()
        .collect::<Vec<Sound>>();

      assert_eq!(
        (
          world.get::<Knot>(knot).unwrap().open,
          tally.score,
          tally.tangles,
          world.query::<&Lifetime>().iter(&world).count(),
          sounds.as_slice(),
        ),
        expected,
      );
    }

    case(false, false, true, (true, 0, 2, 0, &[]));
    case(true, true, true, (true, 0, 2, 0, &[]));
    case(true, false, false, (false, 0, 2, 0, &[]));
    case(true, false, true, (false, 50, 1, 12, &[Sound::Chime]));
  }

  #[test]
  fn pulse() {
    #[track_caller]
    fn case(
      open: bool,
      turn: f32,
      rows: u32,
      expected: (bool, f32, Visibility, Option<&str>),
    ) {
      let (mut world, knot) =
        world(Knot { open, turn }, Tally { rows, ..default() });

      if open {
        world
          .entity_mut(knot)
          .insert((Spot("knot"), Visibility::Inherited));
      }

      world.run_system_once(Knot::pulse).unwrap();

      let (spot, knot, visibility) = (
        world.get::<Spot>(knot).map(|spot| spot.0),
        world.get::<Knot>(knot).unwrap(),
        world.get::<Visibility>(knot).unwrap(),
      );

      assert_eq!((knot.open, knot.turn, *visibility, spot), expected);
    }

    case(false, 0.0, 15, (false, 0.0, Visibility::Hidden, None));
    case(
      false,
      0.0,
      16,
      (true, 43.0, Visibility::Inherited, Some("knot")),
    );
    case(false, 41.0, 16, (false, 41.0, Visibility::Hidden, None));
    case(
      true,
      41.0,
      16,
      (true, 41.0, Visibility::Inherited, Some("knot")),
    );
    case(
      true,
      40.0,
      16,
      (false, 52.000_732, Visibility::Hidden, None),
    );
  }
}
