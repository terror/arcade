use super::*;

#[derive(Clone, Copy, Component, Debug, PartialEq)]
pub(crate) struct Shuttle {
  pub(crate) arrival: f32,
  pub(crate) lane: Lane,
  pub(crate) reverse: bool,
}

impl Shuttle {
  const BLINK: f32 = 0.25;

  const SPARKS: u8 = 8;

  pub(crate) const WINDOW: f32 = 0.6;

  pub(crate) fn bundle(self, skin: &Skin, beat: f32) -> impl Bundle {
    let frames = skin.frames(self.lane, self.reverse);

    (
      self,
      Sprite::from_image(frames.first().cloned().unwrap_or_default()),
      Animation::new(frames, Self::BLINK),
      Transform::from_translation(self.point(beat).extend(self.lane.depth())),
    )
  }

  fn crossing(self, beat: f32) -> bool {
    (beat - self.arrival).abs() <= Self::WINDOW
  }

  pub(crate) fn due<'a>(
    shuttles: impl IntoIterator<Item = &'a Self>,
    beat: f32,
  ) -> Option<Self> {
    shuttles
      .into_iter()
      .copied()
      .filter(|shuttle| shuttle.crossing(beat))
      .min_by(|a, b| a.arrival.total_cmp(&b.arrival))
  }

  pub(crate) fn key(self) -> Direction {
    if self.reverse {
      self.lane.side.opposite()
    } else {
      self.lane.side
    }
  }

  pub(crate) fn lapse(
    shuttles: Query<(Entity, &Shuttle)>,
    warp: Res<Warp>,
    mut commands: Commands,
    mut tally: ResMut<Tally>,
  ) {
    for (entity, shuttle) in &shuttles {
      if warp.beat - shuttle.arrival > Self::WINDOW {
        commands.entity(entity).despawn();
        tally.tangle();
      }
    }
  }

  pub(crate) fn mark(
    shuttles: Query<(Entity, &Shuttle), Without<Spot>>,
    warp: Res<Warp>,
    mut commands: Commands,
  ) {
    for (entity, shuttle) in &shuttles {
      if shuttle.crossing(warp.beat) {
        commands.entity(entity).insert(shuttle.spot());
      }
    }
  }

  fn point(self, beat: f32) -> Vec2 {
    self.lane.point(self.arrival - beat)
  }

  pub(crate) fn slide(
    warp: Res<Warp>,
    mut shuttles: Query<(&Shuttle, &mut Transform)>,
  ) {
    for (shuttle, mut transform) in &mut shuttles {
      transform.translation =
        shuttle.point(warp.beat).extend(transform.translation.z);
    }
  }

  fn spot(self) -> Spot {
    Spot(match self.key() {
      Direction::Down => "down",
      Direction::Left => "left",
      Direction::Right => "right",
      Direction::Up => "up",
    })
  }

  pub(crate) fn strike(
    controls: Res<Controls>,
    shuttles: Query<(Entity, &Shuttle)>,
    time: Res<Time<Virtual>>,
    warp: Res<Warp>,
    mut commands: Commands,
    mut scarf: ResMut<Scarf>,
    mut tally: ResMut<Tally>,
  ) {
    let Some(turn) = controls.turn.filter(|_| !time.is_paused()) else {
      return;
    };

    let caught = shuttles
      .iter()
      .filter(|(_, shuttle)| {
        shuttle.crossing(warp.beat) && shuttle.key() == turn
      })
      .min_by(|a, b| a.1.arrival.total_cmp(&b.1.arrival));

    if let Some((entity, shuttle)) = caught {
      commands.entity(entity).despawn();
      commands.spawn(Sound::Coin);
      scarf.weave(shuttle.lane.ink);
      tally.weave();

      Burst::spawn(
        &mut commands,
        Bench::CENTER,
        shuttle.lane.ink,
        Self::SPARKS,
      );
    } else {
      tally.tangle();
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, engine::Lifetime};

  fn shuttle(arrival: f32, lane: usize, reverse: bool) -> Shuttle {
    Shuttle {
      arrival,
      lane: Lane::ALL[lane],
      reverse,
    }
  }

  fn world(beat: f32) -> World {
    let mut world = World::new();

    world.insert_resource(Warp { beat, ..default() });
    world.init_resource::<Scarf>();
    world.init_resource::<Tally>();
    world.init_resource::<Time<Virtual>>();

    world
  }

  #[test]
  fn due() {
    #[track_caller]
    fn case(beat: f32, expected: Option<Direction>) {
      assert_eq!(
        Shuttle::due(&[shuttle(3.5, 2, true), shuttle(3.0, 0, false)], beat)
          .map(Shuttle::key),
        expected,
      );
    }

    case(2.3, None);
    case(2.5, Some(Direction::Left));
    case(3.2, Some(Direction::Left));
    case(3.8, Some(Direction::Down));
    case(4.2, None);
  }

  #[test]
  fn lapse() {
    let mut world = world(3.7);

    world.resource_mut::<Tally>().streak = 2;

    let shuttles =
      [3.0, 6.0].map(|arrival| world.spawn(shuttle(arrival, 0, false)).id());

    world.run_system_once(Shuttle::lapse).unwrap();

    assert_eq!(
      (
        shuttles.map(|shuttle| world.get_entity(shuttle).is_ok()),
        *world.resource::<Tally>(),
      ),
      (
        [false, true],
        Tally {
          tangles: 1,
          ..default()
        },
      ),
    );
  }

  #[test]
  fn mark() {
    let mut world = world(2.5);

    let shuttles = [(3.0, 0, false), (3.0, 2, true), (6.0, 1, false)].map(
      |(arrival, lane, reverse)| {
        world.spawn(shuttle(arrival, lane, reverse)).id()
      },
    );

    world.run_system_once(Shuttle::mark).unwrap();

    assert_eq!(
      shuttles.map(|shuttle| world.get::<Spot>(shuttle).map(|spot| spot.0)),
      [Some("left"), Some("down"), None],
    );
  }

  #[test]
  fn slide() {
    let mut world = world(1.0);

    let entity = world
      .spawn(shuttle(3.0, 0, false).bundle(&Skin::default(), 0.0))
      .id();

    let before = world.get::<Transform>(entity).unwrap().translation;

    world.run_system_once(Shuttle::slide).unwrap();

    assert_eq!(
      (before, world.get::<Transform>(entity).unwrap().translation),
      (Vec3::new(-72.0, 10.0, 3.3), Vec3::new(-48.0, 10.0, 3.3)),
    );
  }

  #[test]
  fn strike() {
    #[track_caller]
    fn case(
      turn: Option<Direction>,
      beat: f32,
      paused: bool,
      expected: (u32, u32, u8, &[Ink], usize, usize, &[Sound]),
    ) {
      let mut world = world(beat);

      if paused {
        world.resource_mut::<Time<Virtual>>().pause();
      }

      world.insert_resource(Controls { turn, ..default() });

      world.spawn(shuttle(3.0, 0, false));
      world.spawn(shuttle(6.0, 0, false));
      world.spawn(shuttle(3.2, 1, true));

      world.run_system_once(Shuttle::strike).unwrap();

      let tally = *world.resource::<Tally>();

      let shuttles = world.query::<&Shuttle>().iter(&world).count();

      let sparks = world.query::<&Lifetime>().iter(&world).count();

      let sounds = world
        .query::<&Sound>()
        .iter(&world)
        .copied()
        .collect::<Vec<Sound>>();

      assert_eq!(
        (
          tally.rows,
          tally.score,
          tally.tangles,
          world.resource::<Scarf>().0.as_slice(),
          shuttles,
          sparks,
          sounds.as_slice(),
        ),
        expected,
      );
    }

    case(None, 3.0, false, (0, 0, 0, &[], 3, 0, &[]));
    case(Some(Direction::Left), 3.0, true, (0, 0, 0, &[], 3, 0, &[]));
    case(
      Some(Direction::Left),
      3.0,
      false,
      (1, 10, 0, &[Ink::Cherry], 2, 8, &[Sound::Coin]),
    );
    case(
      Some(Direction::Left),
      3.7,
      false,
      (1, 10, 0, &[Ink::Aqua], 2, 8, &[Sound::Coin]),
    );
    case(
      Some(Direction::Right),
      3.0,
      false,
      (0, 0, 1, &[], 3, 0, &[]),
    );
    case(Some(Direction::Up), 3.0, false, (0, 0, 1, &[], 3, 0, &[]));
    case(Some(Direction::Left), 1.0, false, (0, 0, 1, &[], 3, 0, &[]));
  }
}
