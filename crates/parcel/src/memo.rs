use super::*;

#[derive(Debug, Default, PartialEq, Resource)]
pub(crate) struct Memo {
  pub(crate) age: f32,
  pub(crate) flash: f32,
  pub(crate) issued: u32,
  pub(crate) landed: Option<Order>,
  pub(crate) pending: Option<Order>,
}

impl Memo {
  const BLINK: f32 = 0.25;

  const CADENCE: u32 = 5;

  const DROP: f32 = 92.0;

  const FIRST: u32 = 6;

  const FLASH: f32 = 1.5;

  const FLIGHT: f32 = 1.5;

  const FLUTTER: f32 = 9.0;

  const FRAGILE: u32 = 3;

  const JOLT: f32 = 2.0;

  const SPARKS: u8 = 6;

  const SWAY: f32 = 12.0;

  const TICKING: u32 = 5;

  pub(crate) fn allows(&self, kind: Kind) -> bool {
    match kind {
      Kind::Fragile => self.issued >= Self::FRAGILE,
      Kind::Plain => true,
      Kind::Ticking => self.issued >= Self::TICKING,
    }
  }

  pub(crate) fn due(dealt: u32) -> bool {
    dealt
      .checked_sub(Self::FIRST)
      .is_some_and(|extra| extra.is_multiple_of(Self::CADENCE))
  }

  pub(crate) fn flutter(
    time: Res<Time>,
    mut belt: ResMut<Belt>,
    mut commands: Commands,
    mut memo: ResMut<Memo>,
    mut shake: ResMut<Shake>,
    mut signs: ResMut<Signs>,
  ) {
    let delta = time.delta_secs();

    if memo.flash > 0.0 {
      memo.flash = (memo.flash - delta).max(0.0);
    }

    let Some(order) = memo.pending else {
      return;
    };

    memo.age += delta;

    if memo.age < Self::FLIGHT {
      return;
    }

    match order {
      Order::Fragile => belt.primer = Some(Kind::Fragile),
      Order::Swap(first, second) => signs.swap(first, second),
      Order::Ticking => belt.primer = Some(Kind::Ticking),
    }

    memo.flash = Self::FLASH;
    memo.issued += 1;
    memo.landed = memo.pending.take();

    shake.jolt(Self::JOLT);
    Burst::spawn(&mut commands, Paper::REST, Ink::Bone, Self::SPARKS);
  }

  pub(crate) fn issue(&mut self, rng: &mut Rng) {
    self.age = 0.0;

    self.pending = match self.issued + 1 {
      1 => Some(Order::Swap(Direction::Left, Direction::Right)),
      Self::FRAGILE => Some(Order::Fragile),
      Self::TICKING => Some(Order::Ticking),
      _ => rng.pick(&Order::SWAPS),
    };
  }

  pub(crate) fn lit(&self, direction: Direction) -> bool {
    self.flash % (2.0 * Self::BLINK) > Self::BLINK
      && self.landed.is_some_and(|order| order.flashes(direction))
  }

  pub(crate) fn position(&self) -> Option<Vec2> {
    if self.pending.is_some() {
      let fall = (1.0 - self.age / Self::FLIGHT).max(0.0);

      Some(
        Paper::REST
          + Vec2::new(
            Self::SWAY * fall * (self.age * Self::FLUTTER).sin(),
            Self::DROP * fall,
          ),
      )
    } else if self.issued > 0 {
      Some(Paper::REST)
    } else {
      None
    }
  }

  pub(crate) fn swapped(&self) -> bool {
    self.flash > 0.0 && matches!(self.landed, Some(Order::Swap(..)))
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*, bevy::ecs::system::RunSystemOnce, engine::Lifetime,
    std::time::Duration,
  };

  #[test]
  fn allows() {
    #[track_caller]
    fn case(issued: u32, expected: [bool; 3]) {
      let memo = Memo {
        issued,
        ..default()
      };

      assert_eq!(
        [Kind::Fragile, Kind::Plain, Kind::Ticking]
          .map(|kind| memo.allows(kind)),
        expected,
      );
    }

    case(2, [false, true, false]);
    case(3, [true, true, false]);
    case(5, [true, true, true]);
  }

  #[test]
  fn due() {
    #[track_caller]
    fn case(dealt: u32, expected: bool) {
      assert_eq!(Memo::due(dealt), expected);
    }

    case(0, false);
    case(5, false);
    case(6, true);
    case(7, false);
    case(11, true);
  }

  #[test]
  fn flutter() {
    #[track_caller]
    fn case(memo: Memo, expected: (Memo, Signs, Option<Kind>, usize)) {
      let mut world = World::new();

      let mut time = Time::<()>::default();
      time.advance_by(Duration::from_millis(250));

      world.insert_resource(memo);
      world.insert_resource(time);
      world.init_resource::<Belt>();
      world.init_resource::<Shake>();
      world.init_resource::<Signs>();

      world.run_system_once(Memo::flutter).unwrap();

      let sparks = world.query::<&Lifetime>().iter(&world).count();

      assert_eq!(
        (
          world.resource::<Memo>(),
          *world.resource::<Signs>(),
          world.resource::<Belt>().primer,
          sparks,
        ),
        (&expected.0, expected.1, expected.2, expected.3),
      );
    }

    let swap = Some(Order::Swap(Direction::Left, Direction::Up));

    case(
      Memo {
        flash: 1.0,
        ..default()
      },
      (
        Memo {
          flash: 0.75,
          ..default()
        },
        Signs::default(),
        None,
        0,
      ),
    );

    case(
      Memo {
        age: 0.5,
        pending: swap,
        ..default()
      },
      (
        Memo {
          age: 0.75,
          pending: swap,
          ..default()
        },
        Signs::default(),
        None,
        0,
      ),
    );

    case(
      Memo {
        age: 1.25,
        pending: swap,
        ..default()
      },
      (
        Memo {
          age: 1.5,
          flash: 1.5,
          issued: 1,
          landed: swap,
          pending: None,
        },
        Signs {
          left: Shape::Triangle,
          up: Shape::Circle,
          ..default()
        },
        None,
        6,
      ),
    );

    for (order, kind) in [
      (Order::Fragile, Kind::Fragile),
      (Order::Ticking, Kind::Ticking),
    ] {
      case(
        Memo {
          age: 1.25,
          issued: 2,
          pending: Some(order),
          ..default()
        },
        (
          Memo {
            age: 1.5,
            flash: 1.5,
            issued: 3,
            landed: Some(order),
            pending: None,
          },
          Signs::default(),
          Some(kind),
          6,
        ),
      );
    }
  }

  #[test]
  fn issue() {
    let mut rng = Rng::new(1);

    assert_eq!(
      [0, 1, 2, 3, 4].map(|issued| {
        let mut memo = Memo {
          age: 9.0,
          issued,
          ..default()
        };

        memo.issue(&mut rng);

        (memo.age, memo.pending)
      }),
      [
        (0.0, Some(Order::Swap(Direction::Left, Direction::Right))),
        (0.0, Some(Order::Swap(Direction::Right, Direction::Down))),
        (0.0, Some(Order::Fragile)),
        (0.0, Some(Order::Swap(Direction::Up, Direction::Down))),
        (0.0, Some(Order::Ticking)),
      ],
    );
  }

  #[test]
  fn lit() {
    #[track_caller]
    fn case(flash: f32, direction: Direction, expected: bool) {
      let memo = Memo {
        flash,
        landed: Some(Order::Swap(Direction::Left, Direction::Up)),
        ..default()
      };

      assert_eq!(memo.lit(direction), expected);
    }

    case(1.4, Direction::Left, true);
    case(1.4, Direction::Up, true);
    case(1.4, Direction::Right, false);
    case(1.2, Direction::Left, false);
    case(0.0, Direction::Left, false);
  }

  #[test]
  fn position() {
    #[track_caller]
    fn case(memo: &Memo, expected: Option<Vec2>) {
      assert_eq!(memo.position(), expected);
    }

    let pending = Some(Order::Fragile);

    case(&Memo::default(), None);

    case(
      &Memo {
        issued: 1,
        ..default()
      },
      Some(Paper::REST),
    );

    case(
      &Memo {
        pending,
        ..default()
      },
      Some(Vec2::new(44.0, 89.0)),
    );

    case(
      &Memo {
        age: 0.75,
        pending,
        ..default()
      },
      Some(Vec2::new(46.700_264, 43.0)),
    );

    case(
      &Memo {
        age: 9.0,
        pending,
        ..default()
      },
      Some(Paper::REST),
    );
  }

  #[test]
  fn swapped() {
    #[track_caller]
    fn case(flash: f32, landed: Option<Order>, expected: bool) {
      assert_eq!(
        Memo {
          flash,
          landed,
          ..default()
        }
        .swapped(),
        expected,
      );
    }

    let swap = Some(Order::Swap(Direction::Left, Direction::Up));

    case(1.0, swap, true);
    case(0.0, swap, false);
    case(1.0, Some(Order::Fragile), false);
    case(1.0, None, false);
  }
}
