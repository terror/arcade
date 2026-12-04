use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Resource)]
pub(crate) struct Cursor(pub(crate) I16Vec2);

impl Cursor {
  pub(crate) fn draw(
    cursor: Res<Cursor>,
    mut reticle: Single<&mut Transform, With<Reticle>>,
  ) {
    reticle.translation = House::GRID
      .center(cursor.0)
      .as_vec2()
      .extend(reticle.translation.z);
  }

  pub(crate) fn steer(
    controls: Res<Controls>,
    plants: Query<(&Plot, &Plant)>,
    time: Res<Time<Virtual>>,
    mut commands: Commands,
    mut cursor: ResMut<Cursor>,
    mut mirrors: ResMut<Mirrors>,
    mut tally: ResMut<Tally>,
  ) {
    if time.is_paused() {
      return;
    }

    let cell = House::GRID.steer(cursor.0, &controls);

    if cursor.set_if_neq(Self(cell)) {
      commands.spawn(Sound::Blip);
    }

    if !controls.tap {
      return;
    }

    let dark = plants
      .iter()
      .filter(|(plot, plant)| {
        plant.kind.sunny() && !mirrors.beam().lights(plot.0)
      })
      .map(|(plot, _)| plot.0)
      .collect::<Vec<I16Vec2>>();

    if mirrors.flip(cell) {
      if dark.iter().any(|cell| mirrors.beam().lights(*cell)) {
        tally.kindled += 1;
      }

      Burst::spawn(
        &mut commands,
        House::GRID.center(cell).as_vec2(),
        Ink::Aqua,
        4,
      );

      commands.spawn(Sound::Zap);
    }
  }
}

impl Default for Cursor {
  fn default() -> Self {
    Self(Mirrors::ENTRY)
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn draw() {
    let mut world = World::new();

    world.insert_resource(Cursor(I16Vec2::new(11, 7)));

    let reticle = world
      .spawn((Reticle, Transform::from_xyz(0.0, 0.0, 3.0)))
      .id();

    world.run_system_once(Cursor::draw).unwrap();

    assert_eq!(
      world.get::<Transform>(reticle).unwrap().translation,
      Vec3::new(132.0, 84.0, 3.0),
    );
  }

  #[test]
  fn steer() {
    #[track_caller]
    fn case(
      controls: Controls,
      paused: bool,
      expected: ((i16, i16), usize, u32),
      cues: &[Sound],
    ) {
      let mut world = World::new();

      let mut time = Time::<Virtual>::default();

      if paused {
        time.pause();
      }

      world.insert_resource(controls);
      world.insert_resource(time);
      world.init_resource::<Cursor>();
      world.init_resource::<Mirrors>();
      world.init_resource::<Tally>();

      world.spawn((Plant::new(Kind::Seedling, 12.0), Plot(I16Vec2::new(3, 2))));

      world.run_system_once(Cursor::steer).unwrap();

      assert_eq!(
        world
          .query::<&Sound>()
          .iter(&world)
          .copied()
          .collect::<Vec<Sound>>(),
        cues,
      );

      let cursor = world.resource::<Cursor>().0;

      assert_eq!(
        (
          (cursor.x, cursor.y),
          world.resource::<Mirrors>().beam().cells.len(),
          world.resource::<Tally>().kindled,
        ),
        expected,
      );
    }

    let tap = || Controls {
      tap: true,
      ..default()
    };

    case(Controls::default(), false, ((0, 4), 19, 0), &[]);
    case(tap(), false, ((0, 4), 13, 1), &[Sound::Zap]);
    case(tap(), true, ((0, 4), 19, 0), &[]);

    case(
      Controls {
        step: Some(Direction::Right),
        ..tap()
      },
      false,
      ((1, 4), 19, 0),
      &[Sound::Blip],
    );

    case(
      Controls {
        pointer: Some(Vec2::new(-132.0, 84.0)),
        ..default()
      },
      false,
      ((0, 7), 19, 0),
      &[Sound::Blip],
    );
  }
}
