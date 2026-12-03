use super::*;

#[derive(Component, Debug, Default, PartialEq)]
#[require(Sprite)]
pub(crate) struct Waiter {
  pub(crate) shove: f32,
  pub(crate) speed: f32,
}

impl Waiter {
  const BUMP: f32 = 0.5;

  const FRICTION: f32 = 2.5;

  const LIMIT: f32 = 144.0;

  pub(crate) const SIZE: Vec2 = Vec2::new(17.0, 33.0);

  const SLACK: f32 = 24.0;

  const STRIDE: f32 = 5.0;

  const THRUST: f32 = 260.0;

  pub(crate) const TRAY: f32 = Self::Y + Self::SIZE.y / 2.0;

  pub(crate) const Y: f32 = Cafe::FLOOR + Self::SIZE.y / 2.0;

  pub(crate) fn pivot(transform: &Transform) -> Vec2 {
    Vec2::new(transform.translation.x, Self::TRAY)
  }

  pub(crate) fn ride(
    controls: Res<Controls>,
    skin: Res<Skin>,
    time: Res<Time>,
    tower: Res<Tower>,
    waiter: Single<(&mut Waiter, &mut Sprite, &mut Transform)>,
  ) {
    let (mut waiter, mut sprite, mut transform) = waiter.into_inner();

    let delta = time.delta_secs();

    let x = transform.translation.x;

    let drive = if tower.spill.is_some() {
      0.0
    } else {
      controls.pointer.map_or(controls.axis.x, |pointer| {
        ((pointer.x - x) / Self::SLACK).clamp(-1.0, 1.0)
      })
    };

    let speed = waiter.speed
      + (drive * Self::THRUST - Self::FRICTION * waiter.speed) * delta;

    let target = x + speed * delta;

    let (speed, shove) = if target.abs() > Self::LIMIT {
      (0.0, -waiter.speed * Self::BUMP)
    } else {
      (speed, speed - waiter.speed)
    };

    let x = target.clamp(-Self::LIMIT, Self::LIMIT);

    let [still, stride] = &skin.waiter;

    let frame = if (x / Self::STRIDE).rem_euclid(2.0) < 1.0 {
      still
    } else {
      stride
    };

    if sprite.image != *frame {
      sprite.image = frame.clone();
    }

    transform.translation.x = x;

    *waiter = Self { shove, speed };
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, std::time::Duration};

  #[test]
  fn pivot() {
    assert_eq!(
      Waiter::pivot(&Transform::from_xyz(7.0, Waiter::Y, 2.0)),
      Vec2::new(7.0, -55.0),
    );
  }

  #[test]
  fn ride() {
    #[track_caller]
    fn case(
      controls: Controls,
      spill: Option<Timer>,
      x: f32,
      speed: f32,
      expected: (f32, f32, f32, bool),
    ) {
      let mut world = World::new();

      let mut images = Assets::<Image>::default();

      let skin = Skin::new(&mut images).unwrap();

      let stride = skin.waiter[1].clone();

      let mut time = Time::<()>::default();
      time.advance_by(Duration::from_millis(250));

      world.insert_resource(controls);
      world.insert_resource(skin);
      world.insert_resource(time);

      world.insert_resource(Tower { spill, ..default() });

      let waiter = world
        .spawn((
          Waiter { shove: 0.0, speed },
          Transform::from_xyz(x, Waiter::Y, 2.0),
        ))
        .id();

      world.run_system_once(Waiter::ride).unwrap();

      let Waiter { shove, speed } = *world.get::<Waiter>(waiter).unwrap();

      assert_eq!(
        (
          world.get::<Transform>(waiter).unwrap().translation.x,
          speed,
          shove,
          world.get::<Sprite>(waiter).unwrap().image == stride,
        ),
        expected,
      );
    }

    let axis = |x| Controls {
      axis: Vec2::new(x, 0.0),
      ..default()
    };

    let pointer = |x| Controls {
      pointer: Some(Vec2::new(x, 0.0)),
      ..default()
    };

    case(axis(0.0), None, 0.0, 0.0, (0.0, 0.0, 0.0, false));
    case(axis(1.0), None, 0.0, 0.0, (16.25, 65.0, 65.0, true));
    case(axis(-1.0), None, 0.0, 0.0, (-16.25, -65.0, -65.0, false));
    case(axis(0.0), None, 0.0, 80.0, (7.5, 30.0, -50.0, true));
    case(
      pointer(-90.0),
      None,
      0.0,
      0.0,
      (-16.25, -65.0, -65.0, false),
    );
    case(pointer(12.0), None, 0.0, 0.0, (8.125, 32.5, 32.5, true));
    case(axis(1.0), None, 142.0, 80.0, (144.0, 0.0, -40.0, false));

    case(
      axis(1.0),
      Some(Timer::from_seconds(1.0, TimerMode::Once)),
      0.0,
      0.0,
      (0.0, 0.0, 0.0, false),
    );
  }
}
