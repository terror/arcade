use super::*;

#[derive(Debug, PartialEq, Resource)]
pub(crate) struct Kitchen {
  pub(crate) fuse: Timer,
  pub(crate) lobbed: u16,
}

impl Kitchen {
  const DELAY: f32 = 0.6;

  const GAP: f32 = 1.8;

  const HATCH: Vec2 = Vec2::new(132.0, 80.0);

  const LOFT: f32 = 50.0;

  const OPENING: [f32; 2] = [5.0, 48.0];

  const PACE: f32 = 2.6;

  const QUICKEN: f32 = 0.12;

  const RANGE: f32 = 120.0;

  const REACH: f32 = 100.0;

  const RUSH: f32 = 1.3;

  const SPREAD: f32 = 40.0;

  const STEP: u16 = 5;

  const STRAIN: f32 = 0.06;

  const WIDEN: f32 = 6.0;

  pub(crate) fn level(&self) -> f32 {
    f32::from(self.lobbed / Self::STEP)
  }

  pub(crate) fn lob(
    skin: Res<Skin>,
    time: Res<Time>,
    tower: Res<Tower>,
    waiter: Single<&Transform, With<Waiter>>,
    mut commands: Commands,
    mut kitchen: ResMut<Kitchen>,
    mut rng: ResMut<Rng>,
  ) {
    if tower.spill.is_some() || !kitchen.fuse.tick(time.delta()).just_finished()
    {
      return;
    }

    let [first, second] = Self::OPENING;

    let (kind, side, target) = match kitchen.lobbed {
      0 => (Kind::Plate, -1.0, first),
      1 => (Kind::Plate, 1.0, second),
      _ => (
        Kind::grade(rng.roll(), kitchen.level()),
        if rng.roll() < 0.5 { -1.0 } else { 1.0 },
        (waiter.translation.x + (rng.roll() * 2.0 - 1.0) * kitchen.spread())
          .clamp(-Self::RANGE, Self::RANGE),
      ),
    };

    let origin = Vec2::new(side * Self::HATCH.x, Self::HATCH.y);

    let gravity = kind.gravity();

    let drop = (origin.y - Waiter::TRAY - tower.height()).max(0.0);

    let flight = (Self::LOFT
      + (Self::LOFT.powi(2) + 2.0 * gravity * drop).sqrt())
      / gravity;

    commands.spawn((
      Dish::bundle(
        kind,
        &skin,
        origin,
        Vec2::new((target - origin.x) / flight, Self::LOFT),
      ),
      Spot("dish"),
    ));

    commands.spawn(Sound::Jump);

    kitchen.lobbed = kitchen.lobbed.saturating_add(1);
    kitchen.fuse = Timer::from_seconds(kitchen.period(), TimerMode::Once);
  }

  fn period(&self) -> f32 {
    if self.lobbed == 1 {
      Self::GAP
    } else {
      (Self::PACE - Self::QUICKEN * self.level()).max(Self::RUSH)
    }
  }

  fn spread(&self) -> f32 {
    (Self::SPREAD + Self::WIDEN * self.level()).min(Self::REACH)
  }

  pub(crate) fn strain(&self) -> f32 {
    1.0 + Self::STRAIN * self.level()
  }
}

impl Default for Kitchen {
  fn default() -> Self {
    Self {
      fuse: Timer::from_seconds(Self::DELAY, TimerMode::Once),
      lobbed: 0,
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, std::time::Duration};

  #[test]
  fn lob() {
    #[track_caller]
    fn case(
      lobbed: u16,
      elapsed: u64,
      spill: Option<Timer>,
      expected: (Vec<(Kind, Vec3, Vec2)>, u16, f32),
      cues: &[Sound],
    ) {
      let mut world = World::new();

      let mut time = Time::<()>::default();
      time.advance_by(Duration::from_millis(elapsed));

      world.insert_resource(Kitchen {
        lobbed,
        ..default()
      });

      world.insert_resource(Tower { spill, ..default() });

      world.insert_resource(Rng::new(1));
      world.insert_resource(time);
      world.init_resource::<Skin>();

      world
        .spawn((Waiter::default(), Transform::from_xyz(20.0, Waiter::Y, 2.0)));

      world.run_system_once(Kitchen::lob).unwrap();

      assert_eq!(
        world
          .query::<&Sound>()
          .iter(&world)
          .copied()
          .collect::<Vec<Sound>>(),
        cues,
      );

      let dishes = world
        .query::<(&Dish, &Body, &Transform)>()
        .iter(&world)
        .map(|(dish, body, transform)| {
          (dish.0, transform.translation, body.velocity.round())
        })
        .collect::<Vec<(Kind, Vec3, Vec2)>>();

      assert_eq!(
        world
          .query_filtered::<&Spot, With<Dish>>()
          .iter(&world)
          .map(|spot| spot.0)
          .collect::<Vec<&str>>(),
        vec!["dish"; dishes.len()],
      );

      let kitchen = world.resource::<Kitchen>();

      assert_eq!(
        (
          dishes,
          kitchen.lobbed,
          kitchen.fuse.duration().as_secs_f32()
        ),
        expected,
      );
    }

    case(0, 500, None, (vec![], 0, 0.6), &[]);
    case(0, 700, Some(Timer::default()), (vec![], 0, 0.6), &[]);

    case(
      0,
      700,
      None,
      (
        vec![(
          Kind::Plate,
          Vec3::new(-132.0, 80.0, 4.0),
          Vec2::new(59.0, 50.0),
        )],
        1,
        1.8,
      ),
      &[Sound::Jump],
    );

    case(
      1,
      700,
      None,
      (
        vec![(
          Kind::Plate,
          Vec3::new(132.0, 80.0, 4.0),
          Vec2::new(-36.0, 50.0),
        )],
        2,
        2.6,
      ),
      &[Sound::Jump],
    );

    case(
      40,
      700,
      None,
      (
        vec![(
          Kind::Plate,
          Vec3::new(-132.0, 80.0, 4.0),
          Vec2::new(74.0, 50.0),
        )],
        41,
        1.639_999_9,
      ),
      &[Sound::Jump],
    );
  }

  #[test]
  fn pacing() {
    #[track_caller]
    fn case(lobbed: u16, expected: (f32, f32, f32, f32)) {
      let kitchen = Kitchen {
        lobbed,
        ..default()
      };

      assert_eq!(
        (
          kitchen.level(),
          kitchen.period(),
          kitchen.spread(),
          kitchen.strain(),
        ),
        expected,
      );
    }

    case(0, (0.0, 2.6, 40.0, 1.0));
    case(1, (0.0, 1.8, 40.0, 1.0));
    case(10, (2.0, 2.36, 52.0, 1.12));
    case(100, (20.0, 1.3, 100.0, 2.199_999_8));
  }
}
