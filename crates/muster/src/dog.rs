use super::*;

#[derive(Component, Debug, PartialEq)]
#[require(Depth)]
pub(crate) struct Dog {
  pub(crate) barks: u32,
  pub(crate) breath: Timer,
  pub(crate) press: f32,
  pub(crate) roused: u32,
}

impl Dog {
  const BREATH: f32 = 0.6;

  pub(crate) const HOME: Vec2 = Vec2::new(-120.0, 0.0);

  const RADIUS: f32 = 5.0;

  const REACH: f32 = 58.0;

  const RING: f32 = 0.21;

  const SHOVE: f32 = 150.0;

  const SPEED: f32 = 84.0;

  const TAP: f32 = 0.3;

  pub(crate) fn bark(
    controls: Res<Controls>,
    dog: Single<(&mut Dog, &Transform)>,
    skin: Res<Skin>,
    time: Res<Time<Virtual>>,
    mut commands: Commands,
    mut sheep: Query<(&mut Sheep, &Transform)>,
    mut wolves: Query<(&mut Wolf, &Transform)>,
  ) {
    let (mut dog, transform) = dog.into_inner();

    let quick = dog.press < Self::TAP;

    dog.press = if controls.pointer.is_some() {
      dog.press + time.delta_secs()
    } else {
      0.0
    };

    dog.breath.tick(time.delta());

    if !controls.tap || !quick || time.is_paused() || !dog.breath.is_finished()
    {
      return;
    }

    dog.barks += 1;
    dog.breath.reset();

    commands.spawn(Sound::Zap);

    let origin = transform.translation.xy();

    commands.spawn((
      Transient,
      Animation::new(skin.ring.to_vec(), Self::RING / 3.0),
      Lifetime::new(Self::RING),
      Sprite::from_image(skin.ring[0].clone()),
      Transform::from_translation(origin.extend(5.0)),
    ));

    for (mut sheep, transform) in &mut sheep {
      let away = transform.translation.xy() - origin;

      let distance = away.length();

      if sheep.mood.herdable() && distance < Self::REACH {
        if sheep.mood == Mood::Sulking {
          dog.roused += 1;
        }

        sheep.startle(
          away.normalize_or(Vec2::X)
            * Self::SHOVE
            * (1.0 - distance / Self::REACH / 2.0),
        );
      }
    }

    for (mut wolf, transform) in &mut wolves {
      if transform.translation.xy().distance(origin) < Wolf::NERVE {
        wolf.spooked = true;
      }
    }
  }

  pub(crate) fn run(
    controls: Res<Controls>,
    dog: Single<(&mut Transform, &mut Gait), With<Dog>>,
    time: Res<Time>,
  ) {
    let (mut transform, mut gait) = dog.into_inner();

    let step = Self::SPEED * time.delta_secs();

    let position = transform.translation.xy();

    let target = controls
      .pointer
      .unwrap_or(position + controls.axis.normalize_or_zero() * step);

    let next = Pen::confine(position.move_towards(target, step), Self::RADIUS);

    gait.advance(next - position);

    transform.translation = next.extend(transform.translation.z);
  }
}

impl Default for Dog {
  fn default() -> Self {
    let mut breath = Timer::from_seconds(Self::BREATH, TimerMode::Once);
    breath.tick(breath.duration());

    Self {
      barks: 0,
      breath,
      press: 0.0,
      roused: 0,
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  fn sheep(mood: Mood) -> Sheep {
    Sheep {
      mood,
      ..Sheep::new(Kind::Ewe, 9.0)
    }
  }

  #[test]
  fn bark() {
    #[track_caller]
    fn case(
      controls: Controls,
      dog: Dog,
      paused: bool,
      expected: (u32, u32, [(Mood, f32); 3], bool, usize),
      sounds: &[Sound],
    ) {
      let mut world = World::new();

      let mut time = Time::<Virtual>::default();
      time.advance_by(Duration::from_millis(100));

      if paused {
        time.pause();
      }

      world.insert_resource(controls);
      world.insert_resource(time);
      world.init_resource::<Skin>();

      let dog = world.spawn((dog, Transform::from_xyz(10.0, 0.0, 3.0))).id();

      let flock = [
        (Mood::Sulking, 39.0),
        (Mood::Grazing, 68.0),
        (Mood::Carried, 20.0),
      ]
      .map(|(mood, x)| {
        world
          .spawn((sheep(mood), Transform::from_xyz(x, 0.0, 3.0)))
          .id()
      });

      let wolf = world
        .spawn((
          Wolf {
            lair: Vec2::ZERO,
            prey: None,
            spooked: false,
          },
          Transform::from_xyz(10.0, 71.0, 3.0),
        ))
        .id();

      world.run_system_once(Dog::bark).unwrap();

      let rings = world.query::<&Lifetime>().iter(&world).count();

      let (barks, roused) = world
        .get::<Dog>(dog)
        .map(|dog| (dog.barks, dog.roused))
        .unwrap();

      let played = world
        .query::<&Sound>()
        .iter(&world)
        .copied()
        .collect::<Vec<Sound>>();

      assert_eq!(
        (
          (
            barks,
            roused,
            flock.map(|sheep| {
              let sheep = world.get::<Sheep>(sheep).unwrap();
              (sheep.mood, sheep.velocity.x)
            }),
            world.get::<Wolf>(wolf).unwrap().spooked,
            rings,
          ),
          played.as_slice(),
        ),
        (expected, sounds),
      );
    }

    let tap = || Controls {
      tap: true,
      ..default()
    };

    let quiet = (
      0,
      0,
      [
        (Mood::Sulking, 0.0),
        (Mood::Grazing, 0.0),
        (Mood::Carried, 0.0),
      ],
      false,
      0,
    );

    case(Controls::default(), Dog::default(), false, quiet, &[]);
    case(tap(), Dog::default(), true, quiet, &[]);

    case(
      tap(),
      Dog {
        press: 0.4,
        ..default()
      },
      false,
      quiet,
      &[],
    );

    case(
      tap(),
      Dog {
        breath: Timer::from_seconds(0.6, TimerMode::Once),
        ..default()
      },
      false,
      quiet,
      &[],
    );

    case(
      tap(),
      Dog::default(),
      false,
      (
        1,
        1,
        [
          (Mood::Grazing, 112.5),
          (Mood::Grazing, 0.0),
          (Mood::Carried, 0.0),
        ],
        true,
        1,
      ),
      &[Sound::Zap],
    );
  }

  #[test]
  fn press() {
    #[track_caller]
    fn case(pointer: Option<Vec2>, expected: f32) {
      let mut world = World::new();

      let mut time = Time::<Virtual>::default();
      time.advance_by(Duration::from_millis(250));

      world.insert_resource(Controls {
        pointer,
        ..default()
      });

      world.insert_resource(time);
      world.init_resource::<Skin>();

      let dog = world
        .spawn((
          Dog {
            press: 0.5,
            ..default()
          },
          Transform::default(),
        ))
        .id();

      world.run_system_once(Dog::bark).unwrap();

      assert_eq!(world.get::<Dog>(dog).unwrap().press, expected);
    }

    case(None, 0.0);
    case(Some(Vec2::ZERO), 0.75);
  }

  #[test]
  fn run() {
    #[track_caller]
    fn case(controls: Controls, start: (f32, f32), expected: (f32, f32, bool)) {
      let mut world = World::new();

      let mut time = Time::<()>::default();
      time.advance_by(Duration::from_millis(250));

      world.insert_resource(controls);
      world.insert_resource(time);

      let dog = world
        .spawn((
          Dog::default(),
          Gait::default(),
          Transform::from_xyz(start.0, start.1, 3.0),
        ))
        .id();

      world.run_system_once(Dog::run).unwrap();

      assert_eq!(
        (
          world.get::<Transform>(dog).unwrap().translation,
          world.get::<Gait>(dog).unwrap().left,
        ),
        (Vec3::new(expected.0, expected.1, 3.0), expected.2),
      );
    }

    let axis = |x, y| Controls {
      axis: Vec2::new(x, y),
      ..default()
    };

    case(Controls::default(), (0.0, 0.0), (0.0, 0.0, false));
    case(axis(1.0, 0.0), (0.0, 0.0), (21.0, 0.0, false));
    case(axis(-1.0, 0.0), (0.0, 0.0), (-21.0, 0.0, true));
    case(axis(0.0, 1.0), (0.0, 88.0), (0.0, 90.0, false));
    case(axis(1.0, 0.0), (70.0, 30.0), (90.0, 30.0, false));

    case(
      Controls {
        axis: Vec2::new(-1.0, 0.0),
        pointer: Some(Vec2::new(3.0, 4.0)),
        ..default()
      },
      (0.0, 0.0),
      (3.0, 4.0, false),
    );
  }
}
