use super::*;

#[derive(Debug, Resource)]
pub(crate) struct Tank {
  pub(crate) drops: usize,
  pub(crate) flowing: bool,
  pub(crate) pulse: Timer,
  pub(crate) still: bool,
  pub(crate) water: f32,
}

impl Tank {
  pub(crate) const CAPACITY: f32 = 100.0;

  pub(crate) const COST: f32 = 1.25;

  const OFFSETS: [f32; 8] = [-8.0, 3.0, -3.0, 8.0, -6.0, 1.0, 6.0, -1.0];

  const PERIOD: f32 = 0.08;

  const REFILL: f32 = 50.0;

  const SIP: f32 = 0.5;

  const SPOT: &str = "pond";

  pub(crate) fn beckon(
    spots: Query<(Entity, &Spot)>,
    tank: Res<Tank>,
    mut commands: Commands,
  ) {
    let anchor = spots
      .iter()
      .find(|(_, spot)| spot.0 == Self::SPOT)
      .map(|(entity, _)| entity);

    match (tank.low(), anchor) {
      (true, None) => {
        commands.spawn((
          Spot(Self::SPOT),
          Transform::from_xyz(Sill::POND, Sill::SURFACE, 0.0),
        ));
      }
      (false, Some(anchor)) => commands.entity(anchor).despawn(),
      _ => {}
    }
  }

  pub(crate) fn drinking(&self, x: f32) -> bool {
    self.still && x < Sill::SHORE && self.water < Self::CAPACITY
  }

  pub(crate) fn low(&self) -> bool {
    matches!(Mood::of(self.water), Mood::Worried | Mood::Wrung)
  }

  pub(crate) fn pour(
    cloud: Single<&Transform, With<Cloud>>,
    time: Res<Time>,
    mut commands: Commands,
    mut tank: ResMut<Tank>,
  ) {
    let x = cloud.translation.x;

    let drinking = tank.drinking(x);

    if drinking {
      tank.water =
        (tank.water + Self::REFILL * time.delta_secs()).min(Self::CAPACITY);
    } else if !tank.raining(x) {
      tank.flowing = false;
      tank.pulse.reset();
      return;
    }

    if !tank.pulse.tick(time.delta()).just_finished() {
      return;
    }

    let offset = Self::OFFSETS[tank.drops % Self::OFFSETS.len()];

    tank.drops += 1;

    if !tank.flowing {
      tank.flowing = true;

      commands.spawn(if drinking { Sound::Chime } else { Sound::Slide });
    }

    if drinking {
      commands.spawn((
        Transient,
        Body {
          velocity: Vec2::Y * Droplet::SPEED,
          ..default()
        },
        Lifetime::new(Self::SIP),
        Sprite::from_color(Ink::Aqua, Vec2::splat(2.0)),
        Transform::from_xyz(Sill::POND + offset, Sill::SURFACE, 3.0),
      ));
    } else {
      tank.water -= Self::COST;

      commands.spawn(Droplet::bundle(Vec2::new(
        x + offset,
        Cloud::Y - Cloud::DRIP,
      )));
    }
  }

  pub(crate) fn raining(&self, x: f32) -> bool {
    self.still && x >= Sill::SHORE && self.water >= Self::COST
  }
}

impl Default for Tank {
  fn default() -> Self {
    Self {
      drops: 0,
      flowing: false,
      pulse: Timer::from_seconds(Self::PERIOD, TimerMode::Repeating),
      still: false,
      water: Self::CAPACITY,
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, std::time::Duration};

  #[test]
  fn beckon() {
    #[track_caller]
    fn case(water: f32, expected: &[Vec3]) {
      let mut world = World::new();

      world.insert_resource(Tank { water, ..default() });

      world.spawn((Spot("foo"), Transform::default()));

      for water in [water, 34.0, water] {
        world.resource_mut::<Tank>().water = water;
        world.run_system_once(Tank::beckon).unwrap();
      }

      assert_eq!(
        world
          .query::<(&Spot, &Transform)>()
          .iter(&world)
          .filter(|(spot, _)| spot.0 == "pond")
          .map(|(_, transform)| transform.translation)
          .collect::<Vec<Vec3>>(),
        expected,
      );
    }

    case(35.0, &[]);
    case(34.0, &[Vec3::new(-142.0, -70.0, 0.0)]);
  }

  #[test]
  fn pour() {
    #[track_caller]
    fn case(
      flowing: bool,
      still: bool,
      water: f32,
      x: f32,
      expected: (f32, Vec<Vec3>, Vec<Vec3>, Vec<Sound>),
    ) {
      let mut world = World::new();

      let mut time = Time::<()>::default();
      time.advance_by(Duration::from_millis(100));

      world.insert_resource(time);

      world.insert_resource(Tank {
        flowing,
        still,
        water,
        ..default()
      });

      world.spawn((Cloud, Transform::from_xyz(x, Cloud::Y, 4.0)));

      world.run_system_once(Tank::pour).unwrap();

      let droplets = world
        .query_filtered::<&Transform, With<Droplet>>()
        .iter(&world)
        .map(|transform| transform.translation)
        .collect::<Vec<Vec3>>();

      let sips = world
        .query_filtered::<&Transform, (With<Transient>, Without<Droplet>)>()
        .iter(&world)
        .map(|transform| transform.translation)
        .collect::<Vec<Vec3>>();

      let sounds = world
        .query::<&Sound>()
        .iter(&world)
        .copied()
        .collect::<Vec<Sound>>();

      assert_eq!(
        (world.resource::<Tank>().water, droplets, sips, sounds),
        expected,
      );
    }

    case(false, false, 100.0, 0.0, (100.0, vec![], vec![], vec![]));
    case(false, true, 1.0, 0.0, (1.0, vec![], vec![], vec![]));
    case(false, true, 100.0, -140.0, (100.0, vec![], vec![], vec![]));

    case(
      false,
      true,
      100.0,
      10.0,
      (
        98.75,
        vec![Vec3::new(2.0, 54.0, 3.0)],
        vec![],
        vec![Sound::Slide],
      ),
    );

    case(
      true,
      true,
      100.0,
      10.0,
      (98.75, vec![Vec3::new(2.0, 54.0, 3.0)], vec![], vec![]),
    );

    case(
      false,
      true,
      50.0,
      -140.0,
      (
        55.0,
        vec![],
        vec![Vec3::new(-150.0, -70.0, 3.0)],
        vec![Sound::Chime],
      ),
    );
  }
}
