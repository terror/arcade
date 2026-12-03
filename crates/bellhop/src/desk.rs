use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Resource)]
pub(crate) struct Desk {
  pub(crate) arrived: u32,
  pub(crate) wait: f32,
}

impl Desk {
  const BRISK: f32 = 1.2;

  const CALM: f32 = 6.0;

  const HASTE: f32 = 0.1;

  const OPENING: f32 = 5.0;

  const QUEUE: usize = 5;

  const RETRY: f32 = 0.5;

  const UPPER: [u8; 5] = [2, 3, 4, 5, 6];

  const WELCOME: f32 = 30.0;

  pub(crate) fn arrive(
    guests: Query<&Guest>,
    skin: Res<Skin>,
    time: Res<Time>,
    mut commands: Commands,
    mut desk: ResMut<Desk>,
    mut rng: ResMut<Rng>,
  ) {
    desk.wait -= time.delta_secs();

    if desk.wait > 0.0 {
      return;
    }

    let (kind, from, goal, mood) = match desk.arrived {
      0 => (Kind::Imp, 4, 1, Self::WELCOME),
      1 => (Kind::Imp, 2, 5, Kind::Imp.patience()),
      arrived => {
        let kind = rng.pick(Kind::pool(arrived)).unwrap_or(Kind::Imp);
        let (from, goal) = Self::route(&mut rng);
        (kind, from, goal, kind.patience())
      }
    };

    let place = Place::Landing(from);

    if guests.iter().filter(|guest| guest.place == place).count() >= Self::QUEUE
    {
      desk.wait = Self::RETRY;
      return;
    }

    Guest {
      goal,
      kind,
      mood,
      place,
      ticket: desk.arrived,
    }
    .spawn(&mut commands, &skin, Hotel::feet(from).into());

    desk.wait = Self::gap(desk.arrived);
    desk.arrived += 1;
  }

  fn gap(arrived: u32) -> f32 {
    if arrived == 0 {
      Self::OPENING
    } else {
      u16::try_from(arrived).map_or(Self::BRISK, |arrived| {
        (Self::CALM - Self::HASTE * f32::from(arrived)).max(Self::BRISK)
      })
    }
  }

  fn route(rng: &mut Rng) -> (u8, u8) {
    let roll = rng.roll();

    let upper = rng.pick(&Self::UPPER).unwrap_or(2);

    let shift = rng.pick(&[1, 2, 3, 4]).unwrap_or(1);

    if roll < 0.4 {
      (1, upper)
    } else if roll < 0.7 {
      (upper, 1)
    } else {
      (upper, 2 + (upper - 2 + shift) % 5)
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, std::time::Duration};

  #[test]
  fn arrive() {
    #[track_caller]
    fn case(desk: Desk, crowd: usize, expected: (Desk, Option<Guest>)) {
      let mut world = World::new();

      let mut time = Time::<()>::default();
      time.advance_by(Duration::from_millis(100));

      world.insert_resource(desk);
      world.insert_resource(time);
      world.insert_resource(Rng::new(1));
      world.init_resource::<Skin>();

      for _ in 0..crowd {
        world.spawn(Guest {
          goal: 1,
          kind: Kind::Ghost,
          mood: 1.0,
          place: Place::Landing(4),
          ticket: 9,
        });
      }

      world.run_system_once(Desk::arrive).unwrap();

      assert_eq!(
        (
          *world.resource::<Desk>(),
          world
            .query::<&Guest>()
            .iter(&world)
            .find(|guest| guest.kind != Kind::Ghost)
            .copied(),
        ),
        expected,
      );
    }

    let desk = |arrived, wait| Desk { arrived, wait };

    let guest = |goal, mood, floor, ticket| Guest {
      goal,
      kind: Kind::Imp,
      mood,
      place: Place::Landing(floor),
      ticket,
    };

    case(desk(0, 0.5), 0, (desk(0, 0.4), None));
    case(desk(0, 0.0), 5, (desk(0, 0.5), None));
    case(desk(0, 0.0), 4, (desk(1, 5.0), Some(guest(1, 30.0, 4, 0))));
    case(desk(1, 0.1), 0, (desk(2, 5.9), Some(guest(5, 24.0, 2, 1))));
    case(desk(2, 0.1), 0, (desk(3, 5.8), Some(guest(3, 24.0, 1, 2))));
  }

  #[test]
  fn gap() {
    assert_eq!(
      [0, 1, 20, 48, 70_000].map(Desk::gap),
      [5.0, 5.9, 4.0, 1.2, 1.2],
    );
  }

  #[test]
  fn route() {
    let mut rng = Rng::new(1);

    let mut routes = (0..2000)
      .map(|_| Desk::route(&mut rng))
      .collect::<Vec<(u8, u8)>>();

    routes.sort_unstable();
    routes.dedup();

    assert_eq!(
      (
        routes.len(),
        routes.iter().all(|(from, goal)| from != goal),
        routes.first().copied(),
        routes.last().copied(),
      ),
      (30, true, Some((1, 2)), Some((6, 5))),
    );
  }
}
