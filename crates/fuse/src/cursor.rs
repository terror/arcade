use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Resource)]
pub(crate) struct Cursor(pub(crate) I16Vec2);

impl Cursor {
  const HOME: I16Vec2 = I16Vec2::new(3, 3);

  pub(crate) fn steer(
    chain: Res<Chain>,
    controls: Res<Controls>,
    time: Res<Time<Virtual>>,
    mut commands: Commands,
    mut cursor: ResMut<Cursor>,
    mut rack: ResMut<Rack>,
    mut round: ResMut<Round>,
  ) {
    if time.is_paused() {
      return;
    }

    let cell = Yard::GRID.steer(cursor.0, &controls);

    if cell != cursor.0 {
      cursor.0 = cell;
      commands.spawn(Sound::Blip);
    }

    if controls.tap && chain.launches.is_empty() {
      let rocket = rack.0.get(&cell).copied();

      rack.rotate(cell);

      if rack.0.get(&cell).copied() != rocket {
        round.turns += 1;
        commands.spawn(Sound::Blip);
      }
    }
  }
}

impl Default for Cursor {
  fn default() -> Self {
    Self(Self::HOME)
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn steer() {
    #[track_caller]
    fn case(
      controls: Controls,
      paused: bool,
      running: usize,
      expected: ((i16, i16), Direction, &[Sound], u32),
    ) {
      let mut world = World::new();

      let mut time = Time::<Virtual>::default();

      if paused {
        time.pause();
      }

      world.insert_resource(Chain::ignite(vec![
        Launch {
          cell: I16Vec2::ZERO,
          flights: Vec::new(),
        };
        running
      ]));

      world.insert_resource(controls);
      world.insert_resource(time);
      world.init_resource::<Cursor>();
      world.init_resource::<Rack>();
      world.init_resource::<Round>();

      world.run_system_once(Cursor::steer).unwrap();

      let sounds = world
        .query::<&Sound>()
        .iter(&world)
        .copied()
        .collect::<Vec<Sound>>();

      let cursor = world.resource::<Cursor>().0;

      assert_eq!(
        (
          (cursor.x, cursor.y),
          world.resource::<Rack>().0[&I16Vec2::new(3, 3)].heading,
          sounds.as_slice(),
          world.resource::<Round>().turns,
        ),
        expected,
      );
    }

    let tap = || Controls {
      tap: true,
      ..default()
    };

    case(
      Controls::default(),
      false,
      0,
      ((3, 3), Direction::Up, &[], 0),
    );
    case(
      tap(),
      false,
      0,
      ((3, 3), Direction::Right, &[Sound::Blip], 1),
    );
    case(tap(), true, 0, ((3, 3), Direction::Up, &[], 0));
    case(tap(), false, 1, ((3, 3), Direction::Up, &[], 0));

    case(
      Controls {
        step: Some(Direction::Right),
        ..default()
      },
      false,
      0,
      ((4, 3), Direction::Up, &[Sound::Blip], 0),
    );

    case(
      Controls {
        pointer: Some(Vec2::new(-12.0, 36.0)),
        ..default()
      },
      false,
      0,
      ((3, 4), Direction::Up, &[Sound::Blip], 0),
    );
  }
}
