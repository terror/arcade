use super::*;

#[derive(Debug, Default, PartialEq, Resource)]
pub(crate) struct Chain {
  pub(crate) fired: usize,
  pub(crate) launches: Vec<Launch>,
  pub(crate) timer: Timer,
}

impl Chain {
  const CHEER: usize = 7;

  const FLIGHT: f32 = 0.18;

  const HURRY: f32 = 0.01;

  const PACE: f32 = 0.34;

  const REST: f32 = 0.7;

  const RUSH: f32 = 0.2;

  pub(crate) fn cheer(&self) -> f32 {
    u8::try_from(self.fired.min(Self::CHEER)).map_or(0.0, f32::from)
  }

  pub(crate) fn ignite(launches: Vec<Launch>) -> Self {
    Self {
      launches,
      ..default()
    }
  }

  fn pause(&self) -> f32 {
    if self.fired >= self.launches.len() {
      Self::REST
    } else {
      u8::try_from(self.fired).map_or(Self::RUSH, |fired| {
        (Self::PACE - Self::HURRY * f32::from(fired)).max(Self::RUSH)
      })
    }
  }

  pub(crate) fn settle(
    mut chain: ResMut<Chain>,
    mut rack: ResMut<Rack>,
    mut rng: ResMut<Rng>,
    mut round: ResMut<Round>,
    mut wick: ResMut<Wick>,
  ) {
    if !chain.spent() {
      return;
    }

    if round.passed() {
      round.advance();
      rack.refill(&chain.launches, &mut rng, round.number);
      *wick = Wick::new(round.fuse());
    }

    *chain = Self::default();
  }

  pub(crate) fn spent(&self) -> bool {
    !self.launches.is_empty()
      && self.fired >= self.launches.len()
      && self.timer.is_finished()
  }

  pub(crate) fn step(
    skin: Res<Skin>,
    time: Res<Time>,
    mut chain: ResMut<Chain>,
    mut commands: Commands,
    mut rack: ResMut<Rack>,
  ) {
    if chain.launches.is_empty()
      || !chain.timer.tick(time.delta()).is_finished()
    {
      return;
    }

    let Some(launch) = chain.launches.get(chain.fired).cloned() else {
      return;
    };

    chain.fired += 1;
    chain.timer = Timer::from_seconds(chain.pause(), TimerMode::Once);

    let Some(rocket) = rack.0.remove(&launch.cell) else {
      return;
    };

    let kind = if rocket.kind == Kind::Starter {
      Kind::Starter
    } else {
      Kind::Plain
    };

    let from = Yard::GRID.center(launch.cell).as_vec2();

    commands.spawn(Sound::Zap);

    for flight in launch.flights {
      let to = Yard::GRID.center(flight.to).as_vec2();

      commands.spawn((
        Flare { dud: flight.dud },
        Glide {
          speed: from.distance(to) / Self::FLIGHT,
          target: to,
        },
        Sprite::from_image(skin.image(Rocket {
          heading: flight.heading,
          kind,
        })),
        Transform::from_translation(from.extend(4.0)),
      ));
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, std::time::Duration};

  fn spent(rack: &Rack) -> Chain {
    let mut timer = Timer::default();
    timer.tick(Duration::ZERO);

    let launches = rack.reaction();

    Chain {
      fired: launches.len(),
      launches,
      timer,
    }
  }

  #[test]
  fn cheer() {
    #[track_caller]
    fn case(fired: usize, expected: f32) {
      assert_eq!(Chain { fired, ..default() }.cheer(), expected,);
    }

    case(0, 0.0);
    case(3, 3.0);
    case(20, 7.0);
  }

  #[test]
  fn settle() {
    #[track_caller]
    fn case(
      fired: usize,
      quota: u16,
      expected: (Round, usize, f32, Option<(i16, i16)>),
    ) {
      let mut world = World::new();

      let rack = Rack::opening();

      world.insert_resource(Chain {
        fired,
        ..spent(&rack)
      });

      world.insert_resource(Round {
        chain: Some(3),
        quota,
        turns: 1,
        ..default()
      });

      world.insert_resource(rack);
      world.insert_resource(Rng::new(1));
      world.init_resource::<Wick>();

      world.run_system_once(Chain::settle).unwrap();

      assert_eq!(
        (
          *world.resource::<Round>(),
          world.resource::<Chain>().launches.len(),
          world.resource::<Wick>().0.duration().as_secs_f32(),
          world
            .resource::<Rack>()
            .starter()
            .map(|cell| (cell.x, cell.y)),
        ),
        expected,
      );
    }

    let round = |aimed, number, quota, turns| Round {
      aimed,
      chain: Some(3),
      number,
      quota,
      score: 0,
      turns,
    };

    case(2, 3, (round(0, 1, 3, 1), 3, 6.0, Some((3, 3))));
    case(3, 3, (round(1, 2, 4, 0), 0, 5.8, Some((3, 5))));
    case(3, 4, (round(0, 1, 4, 1), 0, 6.0, Some((3, 3))));
  }

  #[test]
  fn step() {
    #[track_caller]
    fn case(
      rows: &[&str],
      steps: usize,
      expected: (usize, usize, Vec<Glide>, f32, bool, Vec<Sound>),
    ) {
      let mut world = World::new();

      let mut time = Time::<()>::default();
      time.advance_by(Duration::from_millis(100));

      let rack = Rack::parse(rows);

      world.insert_resource(Chain::ignite(rack.reaction()));
      world.insert_resource(rack);
      world.insert_resource(time);
      world.init_resource::<Skin>();

      for _ in 0..steps {
        world.run_system_once(Chain::step).unwrap();
      }

      let glides = world
        .query_filtered::<&Glide, With<Flare>>()
        .iter(&world)
        .copied()
        .collect::<Vec<Glide>>();

      let sounds = world
        .query::<&Sound>()
        .iter(&world)
        .copied()
        .collect::<Vec<Sound>>();

      let chain = world.resource::<Chain>();

      assert_eq!(
        (
          chain.fired,
          world.resource::<Rack>().0.len(),
          glides,
          chain.timer.duration().as_secs_f32(),
          chain.spent(),
          sounds,
        ),
        expected,
      );
    }

    let glide = |speed, x, y| Glide {
      speed,
      target: Vec2::new(x, y),
    };

    case(&[">>"], 1, (0, 2, vec![], 0.0, false, vec![]));
    case(
      &["E>"],
      1,
      (
        1,
        1,
        vec![glide(24.0 / 0.18, -60.0, -60.0)],
        0.33,
        false,
        vec![Sound::Zap],
      ),
    );
    case(
      &["E>"],
      2,
      (
        1,
        1,
        vec![glide(24.0 / 0.18, -60.0, -60.0)],
        0.33,
        false,
        vec![Sound::Zap],
      ),
    );
    case(
      &["N"],
      1,
      (
        1,
        0,
        vec![glide(144.0 / 0.18, -84.0, 84.0)],
        0.7,
        false,
        vec![Sound::Zap],
      ),
    );
    case(
      &["N"],
      8,
      (
        1,
        0,
        vec![glide(144.0 / 0.18, -84.0, 84.0)],
        0.7,
        true,
        vec![Sound::Zap],
      ),
    );
  }
}
