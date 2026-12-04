use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Resource)]
pub(crate) struct Lift {
  pub(crate) busy: f32,
  pub(crate) dwell: f32,
  pub(crate) express: bool,
  pub(crate) floor: u8,
  pub(crate) goal: u8,
  pub(crate) gummed: bool,
  pub(crate) height: f32,
}

impl Lift {
  const ALIGHT: f32 = 0.15;

  const BOARD: f32 = 0.25;

  const DOOR: f32 = 0.25;

  const MIDDLE: f32 = 80.0;

  const RUSH: f32 = 190.0;

  pub(crate) const SEATS: u8 = 3;

  const SNAP: f32 = 0.01;

  const SPEED: f32 = 96.0;

  const SQUELCH: u8 = 8;

  pub(crate) fn center(self) -> f32 {
    self.feet() + f32::from(Car::RISE)
  }

  pub(crate) fn draw(
    cable: Single<&mut Transform, (With<Cable>, Without<Car>)>,
    car: Single<(&mut Sprite, &mut Transform), With<Car>>,
    lift: Res<Lift>,
    skin: Res<Skin>,
  ) {
    let (mut sprite, mut transform) = car.into_inner();

    let mut cable = cable.into_inner();

    let center = lift.center();

    let top = center + Car::SIZE.y / 2.0;

    let image = skin.car(lift.open(), lift.gummed);

    transform.translation.y = center;
    cable.translation.y = f32::midpoint(Hotel::ROOF, top);
    cable.scale.y = Hotel::ROOF - top;

    if sprite.image != image {
      sprite.image = image;
    }
  }

  pub(crate) fn feet(self) -> f32 {
    f32::from(Hotel::GROUND) + self.height
  }

  pub(crate) fn open(self) -> bool {
    self.dwell >= Self::DOOR
  }

  fn rise(floor: u8) -> f32 {
    f32::from(Hotel::feet(floor) - Hotel::GROUND)
  }

  pub(crate) fn serve(
    mut commands: Commands,
    mut guests: Query<(Entity, &mut Guest, &Transform)>,
    mut lift: ResMut<Lift>,
    mut tally: ResMut<Tally>,
  ) {
    if !lift.open() || lift.busy > 0.0 || lift.goal != lift.floor {
      return;
    }

    let floor = lift.floor;

    let leaver = guests
      .iter()
      .filter(|(_, guest, _)| guest.place.riding() && guest.goal == floor)
      .min_by_key(|(_, guest, _)| guest.ticket);

    if let Some((entity, guest, transform)) = leaver {
      tally.delivered += 1;
      tally.score += guest.alight(&mut commands, entity, transform.translation);
      lift.busy = Self::ALIGHT;
      commands.spawn(Sound::Coin);
      return;
    }

    let riders = guests
      .iter()
      .filter_map(|(_, guest, _)| match guest.place {
        Place::Car(seat) => Some((seat, guest.kind)),
        Place::Landing(_) => None,
      })
      .collect::<Vec<(u8, Kind)>>();

    let room = Self::SEATS
      .saturating_sub(riders.iter().map(|(_, kind)| kind.weight()).sum());

    let seat = (0..Self::SEATS)
      .find(|seat| riders.iter().all(|(taken, _)| taken != seat));

    let boarder = guests
      .iter_mut()
      .filter(|(_, guest, transform)| {
        guest.place == Place::Landing(floor)
          && transform.translation.x >= Guest::REACH
          && guest.kind.weight() <= room
          && !riders.iter().any(|(_, kind)| kind.clashes(guest.kind))
      })
      .min_by_key(|(_, guest, _)| guest.ticket);

    if let (Some(seat), Some((_, mut guest, transform))) = (seat, boarder) {
      let seat = if guest.kind.weight() == Self::SEATS {
        1
      } else {
        seat
      };

      if !guest.happy() {
        tally.rescued += 1;
      }

      guest.board(seat);

      lift.busy = ((Guest::seat(seat) - transform.translation.x)
        / guest.kind.pace())
      .max(Self::BOARD);

      lift.gummed |= guest.kind == Kind::Slime;

      commands.spawn(Sound::Chime);
    }
  }

  pub(crate) fn steer(
    controls: Res<Controls>,
    time: Res<Time<Virtual>>,
    mut commands: Commands,
    mut lift: ResMut<Lift>,
  ) {
    let turn = controls
      .turn
      .filter(|turn| matches!(turn, Direction::Down | Direction::Up));

    if time.is_paused() || lift.express || !(controls.tap || turn.is_some()) {
      return;
    }

    if lift.gummed {
      lift.gummed = false;

      Burst::spawn(
        &mut commands,
        Vec2::new(0.0, lift.center()),
        Ink::Lime,
        Self::SQUELCH,
      );

      commands.spawn(Sound::Pop);
    } else if controls.tap {
      lift.express = true;

      lift.goal = if lift.height > Self::MIDDLE {
        1
      } else {
        Hotel::FLOORS
      };

      commands.spawn(Sound::Jump);
    } else {
      let goal = if turn == Some(Direction::Up) {
        (lift.goal + 1).min(Hotel::FLOORS)
      } else {
        lift.goal.saturating_sub(1).max(1)
      };

      if goal != lift.goal {
        lift.goal = goal;
        commands.spawn(Sound::Blip);
      }
    }
  }

  pub(crate) fn travel(time: Res<Time>, mut lift: ResMut<Lift>) {
    let delta = time.delta_secs();

    let held = lift.busy > 0.0;

    lift.busy = (lift.busy - delta).max(0.0);

    let gap = Self::rise(lift.goal) - lift.height;

    if held {
      lift.dwell += delta;
    } else if gap.abs() < Self::SNAP {
      lift.dwell += delta;
      lift.express = false;
      lift.floor = lift.goal;
      lift.height += gap;
    } else {
      let step = delta
        * if lift.express {
          Self::RUSH
        } else {
          Self::SPEED
        };

      lift.dwell = 0.0;
      lift.height += gap.clamp(-step, step);
    }
  }
}

impl Default for Lift {
  fn default() -> Self {
    Self {
      busy: 0.0,
      dwell: 0.0,
      express: false,
      floor: 1,
      goal: 1,
      gummed: false,
      height: 0.0,
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, std::time::Duration};

  fn parked(floor: u8) -> Lift {
    Lift {
      dwell: 1.0,
      floor,
      goal: floor,
      height: Lift::rise(floor),
      ..default()
    }
  }

  #[test]
  fn draw() {
    #[track_caller]
    fn case(lift: Lift, expected: (f32, f32, f32, usize)) {
      let mut world = World::new();

      let skin = Skin::new(&mut Assets::<Image>::default()).unwrap();

      let cars = [(false, false), (true, false), (false, true), (true, true)]
        .map(|(open, gummed)| skin.car(open, gummed));

      world.insert_resource(lift);
      world.insert_resource(skin);

      let cable = world.spawn((Cable, Transform::default())).id();
      let car = world.spawn((Car, Sprite::default())).id();

      world.run_system_once(Lift::draw).unwrap();

      let cable = world.get::<Transform>(cable).unwrap();

      let image = &world.get::<Sprite>(car).unwrap().image;

      assert_eq!(
        (
          world.get::<Transform>(car).unwrap().translation.y,
          cable.translation.y,
          cable.scale.y,
          cars.iter().position(|car| car == image).unwrap(),
        ),
        expected,
      );
    }

    case(
      Lift {
        dwell: 0.0,
        ..parked(1)
      },
      (-81.0, 14.5, 163.0, 0),
    );

    case(parked(6), (79.0, 94.5, 3.0, 1));

    case(
      Lift {
        gummed: true,
        ..parked(3)
      },
      (-17.0, 46.5, 99.0, 3),
    );
  }

  #[test]
  fn serve() {
    #[track_caller]
    fn case(
      lift: Lift,
      guests: &[(Kind, u8, Place, f32)],
      expected: (f32, bool, Vec<Option<Place>>, Tally, &[Sound]),
    ) {
      let mut world = World::new();

      world.insert_resource(lift);
      world.init_resource::<Tally>();

      let guests = (0..)
        .zip(guests)
        .map(|(ticket, (kind, goal, place, x))| {
          world
            .spawn((
              Guest {
                goal: *goal,
                kind: *kind,
                mood: 20.0,
                place: *place,
                ticket,
              },
              Transform::from_xyz(*x, 0.0, 3.0),
            ))
            .id()
        })
        .collect::<Vec<Entity>>();

      world.run_system_once(Lift::serve).unwrap();

      let sounds = world
        .query::<&Sound>()
        .iter(&world)
        .copied()
        .collect::<Vec<Sound>>();

      let lift = world.resource::<Lift>();

      assert_eq!(
        (
          lift.busy,
          lift.gummed,
          guests
            .into_iter()
            .map(|guest| world.get::<Guest>(guest).map(|guest| guest.place))
            .collect::<Vec<Option<Place>>>(),
          *world.resource::<Tally>(),
          sounds.as_slice(),
        ),
        expected,
      );
    }

    let tally = |delivered, score| Tally {
      delivered,
      rescued: 0,
      score,
      stormed: 0,
    };

    let waiting = (Kind::Imp, 1, Place::Landing(4), -36.0);

    case(
      Lift {
        dwell: 0.2,
        ..parked(4)
      },
      &[waiting],
      (0.0, false, vec![Some(Place::Landing(4))], tally(0, 0), &[]),
    );

    case(
      Lift {
        busy: 0.1,
        ..parked(4)
      },
      &[waiting],
      (0.1, false, vec![Some(Place::Landing(4))], tally(0, 0), &[]),
    );

    case(
      Lift {
        goal: 5,
        ..parked(4)
      },
      &[waiting],
      (0.0, false, vec![Some(Place::Landing(4))], tally(0, 0), &[]),
    );

    case(
      parked(4),
      &[waiting],
      (
        0.4,
        false,
        vec![Some(Place::Car(0))],
        tally(0, 0),
        &[Sound::Chime],
      ),
    );

    case(
      parked(4),
      &[
        (Kind::Imp, 1, Place::Landing(4), -121.0),
        (Kind::Imp, 1, Place::Landing(3), -36.0),
        (Kind::Slime, 1, Place::Landing(4), -36.0),
      ],
      (
        1.0,
        true,
        vec![
          Some(Place::Landing(4)),
          Some(Place::Landing(3)),
          Some(Place::Car(0)),
        ],
        tally(0, 0),
        &[Sound::Chime],
      ),
    );

    case(
      parked(4),
      &[
        (Kind::Imp, 4, Place::Car(0), 12.0),
        (Kind::Ghost, 4, Place::Car(1), 0.0),
        waiting,
      ],
      (
        0.15,
        false,
        vec![None, Some(Place::Car(1)), Some(Place::Landing(4))],
        tally(1, 20),
        &[Sound::Coin],
      ),
    );

    case(
      parked(4),
      &[
        (Kind::Chef, 2, Place::Car(1), 0.0),
        (Kind::Vampire, 1, Place::Landing(4), -36.0),
        (Kind::Giant, 1, Place::Landing(4), -56.0),
        (Kind::Imp, 1, Place::Landing(4), -76.0),
      ],
      (
        0.733_333_35,
        false,
        vec![
          Some(Place::Car(1)),
          Some(Place::Landing(4)),
          Some(Place::Landing(4)),
          Some(Place::Car(0)),
        ],
        tally(0, 0),
        &[Sound::Chime],
      ),
    );

    case(
      parked(4),
      &[(Kind::Giant, 1, Place::Landing(4), -36.0)],
      (
        0.4,
        false,
        vec![Some(Place::Car(1))],
        tally(0, 0),
        &[Sound::Chime],
      ),
    );

    case(
      parked(4),
      &[
        (Kind::Imp, 2, Place::Car(0), 12.0),
        (Kind::Imp, 2, Place::Car(1), 0.0),
        (Kind::Imp, 2, Place::Car(2), -12.0),
        waiting,
      ],
      (
        0.0,
        false,
        vec![
          Some(Place::Car(0)),
          Some(Place::Car(1)),
          Some(Place::Car(2)),
          Some(Place::Landing(4)),
        ],
        tally(0, 0),
        &[],
      ),
    );
  }

  #[test]
  fn serve_rescues() {
    #[track_caller]
    fn case(mood: f32, expected: u32) {
      let mut world = World::new();

      world.insert_resource(parked(4));
      world.init_resource::<Tally>();

      world.spawn((
        Guest {
          goal: 1,
          kind: Kind::Imp,
          mood,
          place: Place::Landing(4),
          ticket: 0,
        },
        Transform::from_xyz(-36.0, 0.0, 3.0),
      ));

      world.run_system_once(Lift::serve).unwrap();

      assert_eq!(
        *world.resource::<Tally>(),
        Tally {
          rescued: expected,
          ..default()
        },
      );
    }

    case(12.0, 0);
    case(11.0, 1);
  }

  #[test]
  fn steer() {
    #[track_caller]
    fn case(
      controls: Controls,
      paused: bool,
      lift: Lift,
      expected: (u8, bool, bool, usize, &[Sound]),
    ) {
      let mut world = World::new();

      let mut time = Time::<Virtual>::default();

      if paused {
        time.pause();
      }

      world.insert_resource(controls);
      world.insert_resource(lift);
      world.insert_resource(time);

      world.run_system_once(Lift::steer).unwrap();

      let sounds = world
        .query::<&Sound>()
        .iter(&world)
        .copied()
        .collect::<Vec<Sound>>();

      let lift = world.resource::<Lift>();

      assert_eq!(
        (
          lift.goal,
          lift.express,
          lift.gummed,
          world.query::<&Lifetime>().iter(&world).count(),
          sounds.as_slice(),
        ),
        expected,
      );
    }

    let turn = |turn| Controls {
      turn: Some(turn),
      ..default()
    };

    let tap = || Controls {
      tap: true,
      ..default()
    };

    case(
      Controls::default(),
      false,
      parked(3),
      (3, false, false, 0, &[]),
    );

    case(
      turn(Direction::Up),
      false,
      parked(3),
      (4, false, false, 0, &[Sound::Blip]),
    );

    case(
      turn(Direction::Down),
      false,
      parked(3),
      (2, false, false, 0, &[Sound::Blip]),
    );

    case(
      turn(Direction::Left),
      false,
      parked(3),
      (3, false, false, 0, &[]),
    );

    case(
      turn(Direction::Up),
      false,
      parked(6),
      (6, false, false, 0, &[]),
    );

    case(
      turn(Direction::Down),
      false,
      parked(1),
      (1, false, false, 0, &[]),
    );

    case(
      turn(Direction::Up),
      true,
      parked(3),
      (3, false, false, 0, &[]),
    );

    case(tap(), false, parked(3), (6, true, false, 0, &[Sound::Jump]));
    case(tap(), false, parked(4), (1, true, false, 0, &[Sound::Jump]));

    case(
      turn(Direction::Down),
      false,
      Lift {
        express: true,
        ..parked(3)
      },
      (3, true, false, 0, &[]),
    );

    case(
      turn(Direction::Up),
      false,
      Lift {
        gummed: true,
        ..parked(3)
      },
      (3, false, false, 8, &[Sound::Pop]),
    );
  }

  #[test]
  fn travel() {
    #[track_caller]
    fn case(lift: Lift, expected: Lift) {
      let mut world = World::new();

      let mut time = Time::<()>::default();
      time.advance_by(Duration::from_millis(250));

      world.insert_resource(lift);
      world.insert_resource(time);

      world.run_system_once(Lift::travel).unwrap();

      assert_eq!(*world.resource::<Lift>(), expected);
    }

    case(
      parked(2),
      Lift {
        dwell: 1.25,
        ..parked(2)
      },
    );

    case(
      Lift {
        goal: 4,
        ..parked(2)
      },
      Lift {
        dwell: 0.0,
        floor: 2,
        height: 56.0,
        ..parked(4)
      },
    );

    case(
      Lift {
        goal: 1,
        ..parked(2)
      },
      Lift {
        dwell: 0.0,
        floor: 2,
        height: 8.0,
        ..parked(1)
      },
    );

    case(
      Lift {
        express: true,
        goal: 6,
        ..parked(2)
      },
      Lift {
        dwell: 0.0,
        express: true,
        floor: 2,
        height: 79.5,
        ..parked(6)
      },
    );

    case(
      Lift {
        dwell: 0.0,
        express: true,
        floor: 2,
        height: 96.0,
        ..parked(4)
      },
      Lift {
        dwell: 0.25,
        ..parked(4)
      },
    );

    case(
      Lift {
        busy: 0.5,
        goal: 4,
        ..parked(2)
      },
      Lift {
        busy: 0.25,
        dwell: 1.25,
        goal: 4,
        ..parked(2)
      },
    );
  }
}
