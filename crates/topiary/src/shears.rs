use super::*;

#[derive(Component, Debug, Default, PartialEq)]
pub(crate) struct Shears {
  pub(crate) armed: bool,
}

impl Shears {
  const CLIPPINGS: u8 = 3;

  const LIMIT: Vec2 = Vec2::new(117.0, 69.0);

  const SPEED: f32 = 96.0;

  pub(crate) const START: I16Vec2 = I16Vec2::new(12, 18);

  pub(crate) fn bundle(skin: &Skin) -> impl Bundle {
    (
      Self::default(),
      Spot("shears"),
      Sprite::from_image(skin.reticle.clone()),
      Transform::from_translation(Self::home()),
      children![(
        Blades,
        Sprite::from_image(skin.open.clone()),
        Transform::from_xyz(0.0, -9.0, 0.1),
      )],
    )
  }

  pub(crate) fn grip(
    controls: Res<Controls>,
    skin: Res<Skin>,
    time: Res<Time<Virtual>>,
    mut blades: Single<&mut Sprite, With<Blades>>,
    mut shears: Single<&mut Shears>,
  ) {
    if time.is_paused() {
      return;
    }

    if !shears.armed
      && (controls.tap || !controls.held || controls.pointer.is_some())
    {
      shears.armed = true;
    }

    let image = if shears.armed && controls.held {
      &skin.closed
    } else {
      &skin.open
    };

    if blades.image != *image {
      blades.image = image.clone();
    }
  }

  pub(crate) fn home() -> Vec3 {
    Garden::GRID.center(Self::START).as_vec2().extend(3.0)
  }

  pub(crate) fn reset(shears: Single<(&mut Shears, &mut Transform)>) {
    let (mut shears, mut transform) = shears.into_inner();

    shears.armed = false;
    transform.translation = Self::home();
  }

  pub(crate) fn snip(
    controls: Res<Controls>,
    shears: Single<(&Shears, &Transform)>,
    mut commands: Commands,
    mut hedge: ResMut<Hedge>,
    mut round: ResMut<Round>,
  ) {
    let (shears, transform) = *shears;

    if !(shears.armed && controls.held) {
      return;
    }

    let cells = hedge.under(transform.translation.truncate());

    if cells.is_empty() {
      return;
    }

    for cell in &cells {
      let ink = if hedge.blossoms.contains(cell) {
        Ink::Orchid
      } else {
        Ink::Lime
      };

      Burst::spawn(
        &mut commands,
        Garden::GRID.center(*cell).as_vec2(),
        ink,
        Self::CLIPPINGS,
      );
    }

    hedge.clip(&cells);
    round.snips += u32::try_from(cells.len()).unwrap_or_default();

    commands.spawn(Sound::Pop);
  }

  pub(crate) fn steer(
    controls: Res<Controls>,
    shears: Single<(&Shears, &mut Transform)>,
    time: Res<Time>,
  ) {
    let (shears, mut transform) = shears.into_inner();

    let position = transform.translation.truncate();

    let target = controls
      .pointer
      .filter(|_| shears.armed)
      .unwrap_or_else(|| {
        position
          + controls.axis.clamp_length_max(1.0)
            * Self::SPEED
            * time.delta_secs()
      })
      .clamp(-Self::LIMIT, Self::LIMIT);

    if target != position {
      transform.translation = target.extend(transform.translation.z);
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, std::time::Duration};

  fn world(armed: bool, controls: Controls) -> (World, Entity) {
    let mut world = World::new();

    let mut time = Time::<()>::default();
    time.advance_by(Duration::from_millis(250));

    let skin = Skin::new(&mut Assets::<Image>::default()).unwrap();

    let shears = world.spawn(Shears::bundle(&skin)).id();

    world.get_mut::<Shears>(shears).unwrap().armed = armed;

    world.insert_resource(controls);
    world.insert_resource(skin);
    world.insert_resource(time);
    world.init_resource::<Hedge>();
    world.init_resource::<Round>();
    world.init_resource::<Time<Virtual>>();

    (world, shears)
  }

  #[test]
  fn grip() {
    #[track_caller]
    fn case(paused: bool, controls: Controls, expected: (bool, bool)) {
      let (mut world, shears) = world(false, controls);

      if paused {
        world.resource_mut::<Time<Virtual>>().pause();
      }

      world.run_system_once(Shears::grip).unwrap();

      let closed = world
        .query_filtered::<&Sprite, With<Blades>>()
        .single(&world)
        .unwrap()
        .image
        == world.resource::<Skin>().closed;

      assert_eq!(
        (world.get::<Shears>(shears).unwrap().armed, closed),
        expected,
      );
    }

    let held = || Controls {
      held: true,
      ..default()
    };

    case(false, Controls::default(), (true, false));
    case(false, held(), (false, false));
    case(true, Controls::default(), (false, false));

    case(
      false,
      Controls {
        tap: true,
        ..held()
      },
      (true, true),
    );

    case(
      false,
      Controls {
        pointer: Some(Vec2::ZERO),
        ..held()
      },
      (true, true),
    );
  }

  #[test]
  fn reset() {
    let (mut world, shears) = world(true, Controls::default());

    world.get_mut::<Transform>(shears).unwrap().translation = Vec3::ZERO;

    world.run_system_once(Shears::reset).unwrap();

    assert_eq!(
      (
        world.get::<Shears>(shears).unwrap(),
        world.get::<Transform>(shears).unwrap().translation,
      ),
      (&Shears { armed: false }, Vec3::new(-45.0, 39.0, 3.0)),
    );
  }

  #[test]
  fn snip() {
    #[track_caller]
    fn case(
      armed: bool,
      held: bool,
      position: (f32, f32),
      expected: (usize, usize, u32, usize, &[Sound]),
    ) {
      let (mut world, shears) = world(armed, Controls { held, ..default() });

      world
        .resource_mut::<Hedge>()
        .blossoms
        .insert(I16Vec2::new(14, 7));

      world.get_mut::<Transform>(shears).unwrap().translation =
        Vec3::new(position.0, position.1, 3.0);

      world.run_system_once(Shears::snip).unwrap();

      let sounds = world
        .query::<&Sound>()
        .iter(&world)
        .copied()
        .collect::<Vec<Sound>>();

      let hedge = world.resource::<Hedge>();

      assert_eq!(
        (
          hedge.blossoms.len(),
          hedge.leaves.len(),
          world.resource::<Round>().snips,
          world.query::<&Lifetime>().iter(&world).count(),
          sounds.as_slice(),
        ),
        expected,
      );
    }

    case(false, true, (-45.0, 39.0), (1, 224, 0, 0, &[]));
    case(true, false, (-45.0, 39.0), (1, 224, 0, 0, &[]));
    case(true, true, (-45.0, 39.0), (1, 223, 1, 3, &[Sound::Pop]));
    case(true, true, (-42.0, 36.0), (1, 220, 4, 12, &[Sound::Pop]));
    case(true, true, (-33.0, -27.0), (0, 223, 1, 3, &[Sound::Pop]));
    case(true, true, (-100.0, 0.0), (1, 224, 0, 0, &[]));
  }

  #[test]
  fn steer() {
    #[track_caller]
    fn case(armed: bool, controls: Controls, expected: (f32, f32)) {
      let (mut world, shears) = world(armed, controls);

      world.run_system_once(Shears::steer).unwrap();

      assert_eq!(
        world.get::<Transform>(shears).unwrap().translation,
        Vec3::new(expected.0, expected.1, 3.0),
      );
    }

    let axis = |x, y| Controls {
      axis: Vec2::new(x, y),
      ..default()
    };

    let pointer = |x, y| Controls {
      pointer: Some(Vec2::new(x, y)),
      ..default()
    };

    case(true, Controls::default(), (-45.0, 39.0));
    case(true, axis(1.0, 0.0), (-21.0, 39.0));
    case(true, axis(0.0, -1.0), (-45.0, 15.0));
    case(true, axis(0.0, 1.0), (-45.0, 63.0));
    case(true, pointer(10.0, -20.0), (10.0, -20.0));
    case(true, pointer(-200.0, 200.0), (-117.0, 69.0));
    case(false, pointer(10.0, -20.0), (-45.0, 39.0));
  }
}
