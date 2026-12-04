use super::*;

#[derive(Debug, PartialEq, Resource)]
pub(crate) struct Belt {
  pub(crate) dealt: u32,
  pub(crate) primer: Option<Kind>,
  pub(crate) timer: Timer,
}

impl Belt {
  pub(crate) const CENTER: Vec2 = Vec2::new(-91.0, -48.0);

  const DELAY: f32 = 0.8;

  pub(crate) const END: Vec2 = Vec2::new(-36.0, -48.0);

  pub(crate) const ENTRY: Vec2 = Vec2::new(-150.0, -48.0);

  const FRAGILE: f32 = 0.25;

  const HOP: f32 = 320.0;

  pub(crate) const LIMIT: usize = 6;

  const OPENING: [Shape; 6] = [
    Shape::Square,
    Shape::Circle,
    Shape::Triangle,
    Shape::Star,
    Shape::Circle,
    Shape::Square,
  ];

  const PACE: f32 = 2.6;

  const PITCH: f32 = 26.0;

  const QUICKEN: f32 = 0.035;

  pub(crate) const ROLL: f32 = 0.1;

  const RUSH: f32 = 0.75;

  pub(crate) const SPEED: f32 = 160.0;

  const TICKING: f32 = 0.2;

  pub(crate) fn convey(
    mut packages: Query<(&Package, &Transform, &mut Glide)>,
  ) {
    for (package, transform, mut glide) in &mut packages {
      let route = if package.held(transform.translation.xy()) {
        Glide {
          speed: Self::HOP,
          target: Pelican::BEAK,
        }
      } else {
        Glide {
          speed: Self::SPEED,
          target: Self::slot(package.slot),
        }
      };

      glide.set_if_neq(route);
    }
  }

  fn deal(&mut self, memo: &Memo, rng: &mut Rng) -> (Kind, Shape) {
    let scripted = self.scripted();

    self.dealt += 1;

    if let Some(shape) = scripted {
      return (Kind::Plain, shape);
    }

    let roll = rng.roll();

    let kind = if memo.allows(Kind::Fragile) && roll < Self::FRAGILE {
      Kind::Fragile
    } else if memo.allows(Kind::Ticking) && roll >= 1.0 - Self::TICKING {
      Kind::Ticking
    } else {
      Kind::Plain
    };

    (
      self.primer.take().unwrap_or(kind),
      rng.pick(&Shape::ALL).unwrap_or(Shape::Circle),
    )
  }

  pub(crate) fn feed(
    packages: Query<(), With<Package>>,
    skin: Res<Skin>,
    time: Res<Time>,
    mut belt: ResMut<Belt>,
    mut commands: Commands,
    mut memo: ResMut<Memo>,
    mut rng: ResMut<Rng>,
  ) {
    if !belt.timer.tick(time.delta()).is_finished() {
      return;
    }

    let (kind, shape) = belt.deal(&memo, &mut rng);

    belt.timer =
      Timer::from_seconds(Self::interval(belt.dealt), TimerMode::Once);

    commands.spawn(
      Package {
        kind,
        shape,
        slot: u8::try_from(packages.iter().count()).unwrap_or(u8::MAX),
        stamped: false,
      }
      .bundle(&skin, Self::ENTRY),
    );

    if Memo::due(belt.dealt) {
      memo.issue(&mut rng);
      commands.spawn(Sound::Slide);
    }
  }

  fn interval(dealt: u32) -> f32 {
    u16::try_from(dealt).map_or(Self::RUSH, |dealt| {
      (Self::PACE - Self::QUICKEN * f32::from(dealt)).max(Self::RUSH)
    })
  }

  pub(crate) fn scripted(&self) -> Option<Shape> {
    usize::try_from(self.dealt)
      .ok()
      .and_then(|index| Self::OPENING.get(index).copied())
  }

  pub(crate) fn slot(slot: u8) -> Vec2 {
    Self::END - Vec2::X * Self::PITCH * f32::from(slot.saturating_sub(1))
  }
}

impl Default for Belt {
  fn default() -> Self {
    Self {
      dealt: 0,
      primer: None,
      timer: Timer::from_seconds(Self::DELAY, TimerMode::Once),
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, std::time::Duration};

  fn package(slot: u8) -> Package {
    Package {
      kind: Kind::Plain,
      shape: Shape::Circle,
      slot,
      stamped: false,
    }
  }

  #[test]
  fn convey() {
    #[track_caller]
    fn case(slot: u8, position: Vec2, expected: Glide) {
      let mut world = World::new();

      let entity = world
        .spawn(package(slot).bundle(&Skin::default(), position))
        .id();

      world.run_system_once(Belt::convey).unwrap();

      assert_eq!(*world.get::<Glide>(entity).unwrap(), expected);
    }

    case(
      0,
      Belt::ENTRY,
      Glide {
        speed: 160.0,
        target: Vec2::new(-36.0, -48.0),
      },
    );

    case(
      0,
      Belt::END,
      Glide {
        speed: 320.0,
        target: Vec2::new(0.0, -4.0),
      },
    );

    case(
      3,
      Belt::ENTRY,
      Glide {
        speed: 160.0,
        target: Vec2::new(-88.0, -48.0),
      },
    );
  }

  #[test]
  fn deal() {
    #[track_caller]
    fn case(
      mut belt: Belt,
      issued: u32,
      expected: (&[(Kind, Shape)], u32, Option<Kind>),
    ) {
      let memo = Memo {
        issued,
        ..default()
      };

      let mut rng = Rng::new(1);

      let dealt = (0..expected.0.len())
        .map(|_| belt.deal(&memo, &mut rng))
        .collect::<Vec<(Kind, Shape)>>();

      assert_eq!((dealt.as_slice(), belt.dealt, belt.primer), expected);
    }

    case(
      Belt::default(),
      5,
      (
        &[
          (Kind::Plain, Shape::Square),
          (Kind::Plain, Shape::Circle),
          (Kind::Plain, Shape::Triangle),
          (Kind::Plain, Shape::Star),
          (Kind::Plain, Shape::Circle),
          (Kind::Plain, Shape::Square),
        ],
        6,
        None,
      ),
    );

    case(
      Belt {
        dealt: 6,
        primer: Some(Kind::Ticking),
        ..default()
      },
      0,
      (
        &[
          (Kind::Ticking, Shape::Square),
          (Kind::Plain, Shape::Triangle),
          (Kind::Plain, Shape::Circle),
          (Kind::Plain, Shape::Star),
        ],
        10,
        None,
      ),
    );

    case(
      Belt {
        dealt: 6,
        ..default()
      },
      5,
      (
        &[
          (Kind::Fragile, Shape::Square),
          (Kind::Plain, Shape::Triangle),
          (Kind::Plain, Shape::Circle),
          (Kind::Fragile, Shape::Star),
          (Kind::Plain, Shape::Circle),
          (Kind::Plain, Shape::Triangle),
          (Kind::Plain, Shape::Star),
          (Kind::Fragile, Shape::Square),
          (Kind::Fragile, Shape::Circle),
          (Kind::Fragile, Shape::Square),
          (Kind::Plain, Shape::Square),
          (Kind::Plain, Shape::Triangle),
        ],
        18,
        None,
      ),
    );
  }

  #[test]
  fn feed() {
    #[track_caller]
    fn case(
      dealt: u32,
      elapsed: u64,
      expected: (Vec<(Package, Vec3)>, u32, f32, Option<Order>),
      sounds: &[Sound],
    ) {
      let mut world = World::new();

      let mut time = Time::<()>::default();
      time.advance_by(Duration::from_millis(elapsed));

      world.insert_resource(Belt { dealt, ..default() });

      world.insert_resource(Rng::new(1));
      world.insert_resource(time);
      world.init_resource::<Memo>();
      world.init_resource::<Skin>();

      world.spawn(package(9));

      world.run_system_once(Belt::feed).unwrap();

      let fed = world
        .query::<(&Package, &Transform)>()
        .iter(&world)
        .map(|(package, transform)| (*package, transform.translation))
        .collect::<Vec<(Package, Vec3)>>();

      let played = world
        .query::<&Sound>()
        .iter(&world)
        .copied()
        .collect::<Vec<Sound>>();

      let belt = world.resource::<Belt>();

      assert_eq!(
        (
          (
            fed,
            belt.dealt,
            belt.timer.duration().as_secs_f32(),
            world.resource::<Memo>().pending,
          ),
          played.as_slice(),
        ),
        (expected, sounds),
      );
    }

    case(0, 700, (Vec::new(), 0, 0.8, None), &[]);

    case(
      0,
      900,
      (
        vec![(
          Package {
            kind: Kind::Plain,
            shape: Shape::Square,
            slot: 1,
            stamped: false,
          },
          Vec3::new(-150.0, -48.0, 3.0),
        )],
        1,
        2.564_999_8,
        None,
      ),
      &[],
    );

    case(
      5,
      900,
      (
        vec![(
          Package {
            kind: Kind::Plain,
            shape: Shape::Square,
            slot: 1,
            stamped: false,
          },
          Vec3::new(-150.0, -48.0, 3.0),
        )],
        6,
        2.389_999_9,
        Some(Order::Swap(Direction::Left, Direction::Right)),
      ),
      &[Sound::Slide],
    );
  }

  #[test]
  fn interval() {
    #[track_caller]
    fn case(dealt: u32, expected: f32) {
      assert_eq!(Belt::interval(dealt), expected);
    }

    case(0, 2.6);
    case(20, 1.899_999_9);
    case(9999, 0.75);
    case(99999, 0.75);
  }
}
