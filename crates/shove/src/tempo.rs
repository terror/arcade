use super::*;

#[derive(Debug, PartialEq, Resource)]
pub(crate) struct Tempo {
  pub(crate) cooldown: Timer,
  pub(crate) idle: Timer,
  pub(crate) queue: VecDeque<Option<Direction>>,
  pub(crate) sink: Timer,
}

impl Tempo {
  const BUFFER: usize = 3;

  pub(crate) const COOLDOWN: f32 = 0.1;

  pub(crate) const DRIFT: f32 = 1.0;

  pub(crate) const NAP: f32 = 6.0;

  const SINK: f32 = 0.5;

  pub(crate) fn listen(
    controls: Res<Controls>,
    time: Res<Time<Virtual>>,
    mut tempo: ResMut<Tempo>,
  ) {
    if time.is_paused() || tempo.queue.len() >= Self::BUFFER {
      return;
    }

    let action = controls.turn.map(Some).or(controls.tap.then_some(None));

    if let Some(action) = action {
      tempo.queue.push_back(action);
    }
  }

  pub(crate) fn once(seconds: f32) -> Timer {
    Timer::from_seconds(seconds, TimerMode::Once)
  }
}

impl Default for Tempo {
  fn default() -> Self {
    Self {
      cooldown: Self::once(Self::COOLDOWN),
      idle: Self::once(Self::NAP),
      queue: VecDeque::new(),
      sink: Self::once(Self::SINK),
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn listen() {
    #[track_caller]
    fn case(
      controls: Controls,
      paused: bool,
      queued: usize,
      expected: &[Option<Direction>],
    ) {
      let mut world = World::new();

      let mut time = Time::<Virtual>::default();

      if paused {
        time.pause();
      }

      world.insert_resource(controls);
      world.insert_resource(time);

      world.insert_resource(Tempo {
        queue: vec![None; queued].into(),
        ..default()
      });

      world.run_system_once(Tempo::listen).unwrap();

      assert_eq!(
        world
          .resource::<Tempo>()
          .queue
          .iter()
          .skip(queued)
          .copied()
          .collect::<Vec<Option<Direction>>>(),
        expected,
      );
    }

    let turn = || Controls {
      tap: true,
      turn: Some(Direction::Left),
      ..default()
    };

    let tap = || Controls {
      tap: true,
      ..default()
    };

    case(Controls::default(), false, 0, &[]);
    case(turn(), false, 0, &[Some(Direction::Left)]);
    case(tap(), false, 2, &[None]);
    case(tap(), false, 3, &[]);
    case(tap(), true, 0, &[]);
  }
}
