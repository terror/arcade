use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Resource)]
pub(crate) struct Warp {
  pub(crate) beat: f32,
  pub(crate) next: [Option<f32>; 4],
}

impl Warp {
  const OPENING: f32 = 3.0;

  pub(crate) fn feed(
    skin: Res<Skin>,
    tally: Res<Tally>,
    mut commands: Commands,
    mut rng: ResMut<Rng>,
    mut warp: ResMut<Warp>,
  ) {
    let beat = warp.beat;

    let twist = tally.twist();

    for (lane, next) in tally.lanes().zip(&mut warp.next) {
      let arrival = next.unwrap_or_else(|| lane.entry(beat));

      *next = Some(if beat < arrival - lane.lead {
        arrival
      } else {
        let shuttle = Shuttle {
          arrival,
          lane,
          reverse: twist > 0.0 && rng.roll() < twist,
        };

        commands.spawn(shuttle.bundle(&skin, beat));

        arrival + lane.period
      });
    }
  }

  pub(crate) fn tick(
    tally: Res<Tally>,
    time: Res<Time>,
    mut warp: ResMut<Warp>,
  ) {
    warp.beat += tally.tempo() * time.delta_secs();
  }
}

impl Default for Warp {
  fn default() -> Self {
    Self {
      beat: 0.0,
      next: [Some(Self::OPENING), None, None, None],
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, std::time::Duration};

  #[test]
  fn feed() {
    #[track_caller]
    fn case(
      beat: f32,
      rows: u32,
      next: [Option<f32>; 4],
      spawned: Option<Shuttle>,
      expected: [Option<f32>; 4],
    ) {
      let mut world = World::new();

      world.insert_resource(Rng::new(0));
      world.insert_resource(Tally { rows, ..default() });
      world.insert_resource(Warp { beat, next });
      world.init_resource::<Skin>();

      world.run_system_once(Warp::feed).unwrap();

      let shuttles = world
        .query::<&Shuttle>()
        .iter(&world)
        .copied()
        .collect::<Vec<Shuttle>>();

      assert_eq!(
        (shuttles, world.resource::<Warp>().next),
        (spawned.into_iter().collect(), expected),
      );
    }

    let shuttle = |arrival, reverse| {
      Some(Shuttle {
        arrival,
        lane: Lane::ALL[0],
        reverse,
      })
    };

    case(
      0.0,
      0,
      Warp::default().next,
      shuttle(3.0, false),
      [Some(6.0), None, None, None],
    );

    case(
      0.4,
      0,
      [Some(6.0), None, None, None],
      None,
      [Some(6.0), None, None, None],
    );

    case(
      24.5,
      8,
      [Some(33.0), None, None, None],
      None,
      [Some(33.0), Some(32.0), None, None],
    );

    case(
      0.5,
      9999,
      [Some(6.0), Some(99.0), Some(99.0), Some(99.0)],
      shuttle(6.0, true),
      [Some(9.0), Some(99.0), Some(99.0), Some(99.0)],
    );
  }

  #[test]
  fn tick() {
    let mut world = World::new();

    let mut time = Time::<()>::default();
    time.advance_by(Duration::from_millis(500));

    world.insert_resource(time);
    world.init_resource::<Tally>();
    world.init_resource::<Warp>();

    world.run_system_once(Warp::tick).unwrap();

    assert_eq!(world.resource::<Warp>().beat, 0.75);
  }
}
