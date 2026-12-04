use super::*;

#[derive(Debug, PartialEq, Resource)]
pub(crate) struct Hand {
  pub(crate) next: Piece,
  pub(crate) piece: Option<Piece>,
  pub(crate) shifts: u32,
  pub(crate) turns: u32,
}

impl Hand {
  pub(crate) fn fall(
    controls: Res<Controls>,
    time: Res<Time>,
    mut clock: ResMut<Clock>,
    mut commands: Commands,
    mut hand: ResMut<Hand>,
    mut well: ResMut<Well>,
  ) {
    let Some(piece) = hand.piece.clone() else {
      return;
    };

    let boost = if controls.axis.y < 0.0 {
      Clock::RUSH
    } else {
      1.0
    };

    if !clock.fall.tick(time.delta().mul_f32(boost)).just_finished() {
      return;
    }

    let lowered = piece.shifted(Direction::Down.vector());

    if well.fits(&lowered) {
      hand.piece = Some(lowered);
    } else {
      well.0.extend(piece.cells());
      hand.piece = None;
      clock.settle = Clock::once(Clock::LOCK);
      commands.spawn(Sound::Thud);
    }
  }

  pub(crate) fn judge(
    hand: Res<Hand>,
    well: Res<Well>,
    mut next: ResMut<NextState<Phase>>,
    mut outcome: ResMut<Outcome>,
  ) {
    if hand.piece.as_ref().is_some_and(|piece| !well.fits(piece)) {
      outcome.0 = "GAME OVER".into();
      next.set(Phase::Over);
    }
  }

  fn place(
    &mut self,
    well: &Well,
    candidates: impl Iterator<Item = Piece>,
  ) -> bool {
    let Some(piece) = candidates.into_iter().find(|piece| well.fits(piece))
    else {
      return false;
    };

    self.piece = Some(piece);

    true
  }

  pub(crate) fn slide(
    controls: Res<Controls>,
    time: Res<Time>,
    well: Res<Well>,
    mut clock: ResMut<Clock>,
    mut hand: ResMut<Hand>,
  ) {
    if controls.axis.x.abs() < 0.5 {
      clock.shift = Clock::once(Clock::DELAY);
      return;
    }

    if !clock.shift.tick(time.delta()).is_finished() {
      return;
    }

    clock.shift = Clock::once(Clock::REPEAT);

    let step = if controls.axis.x > 0.0 {
      Direction::Right
    } else {
      Direction::Left
    };

    let shifted = hand
      .piece
      .as_ref()
      .map(|piece| piece.shifted(step.vector()));

    if hand.place(&well, shifted.into_iter()) {
      hand.shifts += 1;
    }
  }

  pub(crate) fn steer(
    controls: Res<Controls>,
    time: Res<Time<Virtual>>,
    well: Res<Well>,
    mut commands: Commands,
    mut hand: ResMut<Hand>,
  ) {
    let Some(piece) = hand.piece.clone().filter(|_| !time.is_paused()) else {
      return;
    };

    let placed = if controls.tap || controls.turn == Some(Direction::Up) {
      let rotated = piece.rotated();

      let placed = hand.place(
        &well,
        [0, -1, 1]
          .into_iter()
          .map(|kick| rotated.shifted(I16Vec2::new(kick, 0))),
      );

      hand.turns += u32::from(placed);

      placed
    } else if let Some(turn) = controls.turn {
      let placed =
        hand.place(&well, [piece.shifted(turn.vector())].into_iter());

      hand.shifts += u32::from(placed && turn != Direction::Down);

      placed
    } else {
      false
    };

    if placed {
      commands.spawn(Sound::Blip);
    }
  }
}

impl Default for Hand {
  fn default() -> Self {
    Self {
      next: Piece::mono(Ink::Cherry),
      piece: Some(Piece::mono(Ink::Cherry)),
      shifts: 0,
      turns: 0,
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  fn world(controls: Controls, piece: Piece, elapsed: u64) -> World {
    let mut world = World::new();

    let mut time = Time::<()>::default();
    time.advance_by(Duration::from_millis(elapsed));

    world.insert_resource(Hand {
      next: Piece::mono(Ink::Gold),
      piece: Some(piece),
      ..default()
    });

    world.insert_resource(controls);
    world.insert_resource(time);
    world.init_resource::<Clock>();
    world.init_resource::<NextState<Phase>>();
    world.init_resource::<Outcome>();
    world.init_resource::<Time<Virtual>>();
    world.init_resource::<Well>();

    world
  }

  fn origin(world: &World) -> Option<(i16, i16)> {
    world
      .resource::<Hand>()
      .piece
      .as_ref()
      .map(|piece| (piece.origin.x, piece.origin.y))
  }

  #[test]
  fn fall() {
    #[track_caller]
    fn case(
      down: f32,
      height: i16,
      elapsed: u64,
      expected: (Option<(i16, i16)>, usize, Vec<Sound>),
    ) {
      let mut world = world(
        Controls {
          axis: Vec2::new(0.0, down),
          ..default()
        },
        Piece::mono(Ink::Cherry).shifted(I16Vec2::new(0, height - 14)),
        elapsed,
      );

      world.run_system_once(Hand::fall).unwrap();

      let sounds = world
        .query::<&Sound>()
        .iter(&world)
        .copied()
        .collect::<Vec<Sound>>();

      assert_eq!(
        (origin(&world), world.resource::<Well>().0.len(), sounds),
        expected
      );
    }

    case(0.0, 14, 500, (Some((3, 14)), 0, Vec::new()));
    case(0.0, 14, 700, (Some((3, 13)), 0, Vec::new()));
    case(-1.0, 14, 50, (Some((3, 13)), 0, Vec::new()));
    case(0.0, 1, 700, (None, 3, vec![Sound::Thud]));
  }

  #[test]
  fn judge() {
    #[track_caller]
    fn case(blocked: bool, expected: (&str, bool)) {
      let mut world = world(Controls::default(), Piece::mono(Ink::Cherry), 0);

      if blocked {
        world
          .resource_mut::<Well>()
          .0
          .insert(I16Vec2::new(3, 14), Ink::Aqua);
      }

      world.run_system_once(Hand::judge).unwrap();

      assert_eq!(
        (
          world.resource::<Outcome>().0.as_str(),
          matches!(
            world.resource::<NextState<Phase>>(),
            NextState::Pending(Phase::Over),
          ),
        ),
        expected,
      );
    }

    case(false, ("", false));
    case(true, ("GAME OVER", true));
  }

  #[test]
  fn slide() {
    #[track_caller]
    fn case(axis: f32, elapsed: u64, expected: (Option<(i16, i16)>, u32)) {
      let mut world = world(
        Controls {
          axis: Vec2::new(axis, 0.0),
          ..default()
        },
        Piece::mono(Ink::Cherry),
        elapsed,
      );

      world.run_system_once(Hand::slide).unwrap();

      assert_eq!((origin(&world), world.resource::<Hand>().shifts), expected,);
    }

    case(0.0, 300, (Some((3, 14)), 0));
    case(1.0, 100, (Some((3, 14)), 0));
    case(1.0, 300, (Some((4, 14)), 1));
    case(-1.0, 300, (Some((2, 14)), 1));
  }

  #[test]
  fn steer() {
    #[track_caller]
    fn case(
      controls: Controls,
      column: i16,
      expected: Vec<(i16, i16)>,
      counts: (u32, u32),
      cues: &[Sound],
    ) {
      let mut world = world(
        controls,
        Piece::mono(Ink::Cherry).shifted(I16Vec2::new(column - 3, 0)),
        0,
      );

      world.run_system_once(Hand::steer).unwrap();

      let sounds = world
        .query::<&Sound>()
        .iter(&world)
        .copied()
        .collect::<Vec<Sound>>();

      assert_eq!(
        world
          .resource::<Hand>()
          .piece
          .iter()
          .flat_map(Piece::cells)
          .map(|(cell, _)| (cell.x, cell.y))
          .collect::<Vec<(i16, i16)>>(),
        expected,
      );

      let hand = world.resource::<Hand>();

      assert_eq!((hand.shifts, hand.turns), counts);

      assert_eq!(sounds, cues);
    }

    let turn = |turn| Controls {
      turn: Some(turn),
      ..default()
    };

    case(
      Controls::default(),
      3,
      vec![(3, 15), (3, 14), (3, 13)],
      (0, 0),
      &[],
    );
    case(
      turn(Direction::Left),
      3,
      vec![(2, 15), (2, 14), (2, 13)],
      (1, 0),
      &[Sound::Blip],
    );
    case(
      turn(Direction::Left),
      0,
      vec![(0, 15), (0, 14), (0, 13)],
      (0, 0),
      &[],
    );
    case(
      turn(Direction::Down),
      3,
      vec![(3, 14), (3, 13), (3, 12)],
      (0, 0),
      &[Sound::Blip],
    );
    case(
      turn(Direction::Up),
      3,
      vec![(4, 14), (3, 14), (2, 14)],
      (0, 1),
      &[Sound::Blip],
    );
    case(
      turn(Direction::Up),
      0,
      vec![(2, 14), (1, 14), (0, 14)],
      (0, 1),
      &[Sound::Blip],
    );

    case(
      Controls {
        tap: true,
        ..default()
      },
      7,
      vec![(7, 14), (6, 14), (5, 14)],
      (0, 1),
      &[Sound::Blip],
    );
  }
}
