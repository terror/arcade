use super::*;

#[derive(Default, Resource)]
pub struct Shake(f32);

impl Shake {
  const DECAY: f32 = 24.0;

  const RATE: f32 = 45.0;

  pub fn jolt(&mut self, strength: f32) {
    self.0 = self.0.max(strength);
  }

  pub(crate) fn rumble(
    shake: Res<Shake>,
    mut commands: Commands,
    mut last: Local<f32>,
  ) {
    if shake.0 > *last {
      commands.spawn(Sound::Thud);
    }

    *last = shake.0;
  }

  pub(crate) fn tremble(
    time: Res<Time>,
    mut camera: Single<&mut Transform, With<Camera>>,
    mut shake: ResMut<Shake>,
  ) {
    if shake.0 <= 0.0 {
      return;
    }

    shake.0 = (shake.0 - Self::DECAY * time.delta_secs()).max(0.0);

    let sign = if (time.elapsed_secs() * Self::RATE).sin() < 0.0 {
      -1.0
    } else {
      1.0
    };

    camera.translation.y = shake.0.round() * sign;
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn rumble() {
    let mut app = App::new();

    app
      .init_resource::<Shake>()
      .add_systems(Update, Shake::rumble);

    let mut thuds = Vec::new();

    for strength in [0.0, 4.0, 4.0, 2.0, 3.0] {
      app.world_mut().resource_mut::<Shake>().0 = strength;
      app.update();

      let world = app.world_mut();

      thuds.push(world.query::<&Sound>().iter(world).count());
    }

    assert_eq!(thuds, [0, 1, 1, 1, 2]);
  }

  #[test]
  fn tremble() {
    #[track_caller]
    fn case(strength: f32, expected: f32) {
      let mut world = World::new();

      let mut time = Time::<()>::default();
      time.advance_by(Duration::from_millis(100));

      let mut shake = Shake::default();
      shake.jolt(strength);

      world.insert_resource(shake);
      world.insert_resource(time);

      let camera = world
        .spawn((Camera::default(), Transform::from_xyz(0.0, 7.0, 0.0)))
        .id();

      world.run_system_once(Shake::tremble).unwrap();

      assert_eq!(
        world.get::<Transform>(camera).unwrap().translation,
        Vec3::new(0.0, expected, 0.0),
      );
    }

    case(0.0, 7.0);
    case(2.0, 0.0);
    case(4.0, -2.0);
  }
}
