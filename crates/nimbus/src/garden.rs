use super::*;

#[derive(Clone, Debug, Default, PartialEq, Resource)]
pub(crate) struct Garden(pub(crate) [Planter; 5]);

impl Garden {
  const BLINK: f32 = 3.0;

  const CACTI: usize = 2;

  pub(crate) const COLUMNS: [i16; 5] = [-100, -50, 0, 50, 100];

  const EXPOSURE: [f32; 5] = [0.88, 0.94, 1.0, 1.06, 1.12];

  const FLASH: f32 = 0.4;

  const JOLT: f32 = 4.0;

  const LIFT: f32 = 12.0;

  pub(crate) const LIMIT: usize = 3;

  const POINTS: u32 = 20;

  pub(crate) const RIM: f32 = -70.0;

  pub(crate) const SILL: f32 = -84.0;

  const SPARKS: u8 = 8;

  const WINK: f32 = 0.2;

  pub(crate) fn dead(&self) -> usize {
    self.0.iter().filter(|planter| !planter.alive).count()
  }

  pub(crate) fn draw(
    garden: Res<Garden>,
    skin: Res<Skin>,
    time: Res<Time>,
    mut commands: Commands,
    mut pots: Query<(Entity, &Pot, &mut Canvas, Option<&Spot>)>,
  ) {
    let seconds = time.elapsed_secs();

    let blink = seconds % Self::BLINK < Self::WINK;

    let flash = seconds % Self::FLASH < Self::FLASH / 2.0;

    for (entity, pot, mut canvas, spot) in &mut pots {
      let Some(planter) = garden.0.get(pot.0) else {
        continue;
      };

      let bitmap = skin.planter(*planter, blink, flash);

      if canvas.0 != bitmap {
        canvas.0 = bitmap;
      }

      let name = planter.spot();

      if spot.map(|spot| spot.0) == name {
        continue;
      }

      if let Some(name) = name {
        commands.entity(entity).insert(Spot(name));
      } else {
        commands.entity(entity).remove::<Spot>();
      }
    }
  }

  pub(crate) fn judge(
    garden: Res<Garden>,
    mut next: ResMut<NextState<Phase>>,
    mut outcome: ResMut<Outcome>,
  ) {
    if garden.dead() >= Self::LIMIT {
      outcome.0 = "PARCHED".into();
      next.set(Phase::Over);
    }
  }

  fn plots(&self, kind: Kind) -> Vec<usize> {
    self
      .0
      .iter()
      .enumerate()
      .filter(|(_, planter)| planter.alive && planter.kind == kind)
      .map(|(index, _)| index)
      .collect()
  }

  fn rim(index: usize) -> Vec2 {
    Vec2::new(Self::COLUMNS[index].into(), Self::RIM)
  }

  pub(crate) fn swap(
    mut commands: Commands,
    mut garden: ResMut<Garden>,
    mut rng: ResMut<Rng>,
    mut round: ResMut<Round>,
  ) {
    if round.time < round.swap {
      return;
    }

    round.swap += Round::SWAP;

    let cacti = garden.plots(Kind::Cactus);

    let flowers = garden.plots(Kind::Flower);

    let retired = rng
      .pick(&cacti)
      .filter(|_| cacti.len() >= Self::CACTI)
      .map(|index| (index, Planter::default()));

    let planted = rng.pick(&flowers).map(|index| (index, Planter::cactus()));

    if planted.is_some() {
      round.streak = 0;
    }

    for (index, planter) in retired.into_iter().chain(planted) {
      garden.0[index] = planter;
      Burst::spawn(&mut commands, Self::rim(index), Ink::Violet, Self::SPARKS);
      commands.spawn(Sound::Pop);
    }
  }

  pub(crate) fn tend(
    time: Res<Time>,
    mut commands: Commands,
    mut garden: ResMut<Garden>,
    mut round: ResMut<Round>,
    mut shake: ResMut<Shake>,
  ) {
    if garden.dead() >= Self::LIMIT {
      return;
    }

    let delta = time.delta_secs();

    round.time += delta;

    let drying = round.drying();

    let fates = garden
      .0
      .iter_mut()
      .zip(Self::EXPOSURE)
      .map(|(planter, exposure)| planter.tick(drying * exposure, delta))
      .collect::<Vec<Option<Fate>>>();

    for (index, fate) in fates.into_iter().enumerate() {
      match fate {
        Some(Fate::Bloomed) => {
          round.blooms += 1;
          round.score += garden.worth();

          Burst::spawn(
            &mut commands,
            Self::rim(index) + Vec2::Y * Self::LIFT,
            Ink::Orchid,
            Self::SPARKS,
          );

          commands.spawn(Sound::Coin);
        }
        Some(Fate::Died) => {
          shake.jolt(Self::JOLT);

          Burst::spawn(
            &mut commands,
            Self::rim(index),
            Ink::Slate,
            Self::SPARKS,
          );

          commands.spawn(Sound::Hurt);
        }
        None => {}
      }
    }
  }

  fn worth(&self) -> u32 {
    self
      .0
      .iter()
      .filter(|planter| planter.alive)
      .map(|_| Self::POINTS)
      .sum()
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, std::time::Duration};

  fn dead() -> Planter {
    Planter {
      alive: false,
      ..default()
    }
  }

  #[test]
  fn draw() {
    let mut world = World::new();

    let skin = Skin::new().unwrap();

    let expected = skin.planter(Planter::cactus(), true, true);

    world.insert_resource(skin);
    world.init_resource::<Time>();

    world.insert_resource(Garden([
      Planter::default(),
      Planter::cactus(),
      dead(),
      Planter::default(),
      Planter::default(),
    ]));

    let pots = [0, 1, 2].map(|index| {
      world
        .spawn((Pot(index), Canvas(Bitmap::new(1, 1)), Spot("foo")))
        .id()
    });

    world.run_system_once(Garden::draw).unwrap();

    assert_eq!(
      (
        &world.get::<Canvas>(pots[1]).unwrap().0,
        pots.map(|pot| world.get::<Spot>(pot).map(|spot| spot.0)),
      ),
      (&expected, [Some("pot"), Some("cactus"), None]),
    );
  }

  #[test]
  fn judge() {
    #[track_caller]
    fn case(dead: usize, expected: (&str, bool)) {
      let mut world = World::new();

      let mut garden = Garden::default();

      for planter in garden.0.iter_mut().take(dead) {
        planter.alive = false;
      }

      world.insert_resource(garden);
      world.init_resource::<NextState<Phase>>();
      world.init_resource::<Outcome>();

      world.run_system_once(Garden::judge).unwrap();

      assert_eq!(
        (
          world.resource::<Outcome>().0.as_str(),
          matches!(
            world.resource::<NextState<Phase>>(),
            NextState::Pending(Phase::Over),
          ),
        ),
        expected,
      );
    }

    case(2, ("", false));
    case(3, ("PARCHED", true));
  }

  #[test]
  fn swap() {
    #[track_caller]
    fn case(
      time: f32,
      cacti: &[usize],
      expected: (&str, f32, u32, usize, &[Sound]),
    ) {
      let mut world = World::new();

      let mut garden = Garden::default();

      for index in cacti {
        garden.0[*index] = Planter::cactus();
      }

      world.insert_resource(garden);
      world.insert_resource(Rng::new(1));
      world.insert_resource(Round {
        streak: 5,
        time,
        ..default()
      });

      world.run_system_once(Garden::swap).unwrap();

      let kinds = world
        .resource::<Garden>()
        .0
        .iter()
        .map(|planter| match planter.kind {
          Kind::Cactus => 'c',
          Kind::Flower => 'f',
        })
        .collect::<String>();

      let sounds = world
        .query::<&Sound>()
        .iter(&world)
        .copied()
        .collect::<Vec<Sound>>();

      assert_eq!(
        (
          kinds.as_str(),
          world.resource::<Round>().swap,
          world.resource::<Round>().streak,
          world.query::<&Lifetime>().iter(&world).count(),
          sounds.as_slice(),
        ),
        expected,
      );
    }

    case(39.0, &[], ("fffff", 40.0, 5, 0, &[]));
    case(40.0, &[], ("ffffc", 80.0, 0, 8, &[Sound::Pop]));
    case(
      40.0,
      &[0, 4],
      ("cfcff", 80.0, 0, 16, &[Sound::Pop, Sound::Pop]),
    );
  }

  #[test]
  fn tend() {
    #[track_caller]
    fn case(
      planters: [Planter; 2],
      expected: (u32, u32, f32, usize, usize, &[Sound]),
    ) {
      let mut world = World::new();

      let mut time = Time::<()>::default();
      time.advance_by(Duration::from_millis(500));

      let [first, second] = planters;

      world.insert_resource(Garden([first, second, dead(), dead(), default()]));
      world.insert_resource(time);
      world.init_resource::<Round>();
      world.init_resource::<Shake>();

      world.run_system_once(Garden::tend).unwrap();

      let sounds = world
        .query::<&Sound>()
        .iter(&world)
        .copied()
        .collect::<Vec<Sound>>();

      let round = world.resource::<Round>();

      assert_eq!(
        (
          round.blooms,
          round.score,
          round.time,
          world.resource::<Garden>().dead(),
          world.query::<&Lifetime>().iter(&world).count(),
          sounds.as_slice(),
        ),
        expected,
      );
    }

    case([default(), default()], (0, 0, 0.5, 2, 0, &[]));

    case(
      [
        Planter {
          growth: 14.9,
          ..default()
        },
        default(),
      ],
      (1, 60, 0.5, 2, 8, &[Sound::Coin]),
    );

    case(
      [
        Planter {
          moisture: 0.0,
          thirst: 5.9,
          ..default()
        },
        default(),
      ],
      (0, 0, 0.5, 3, 8, &[Sound::Hurt]),
    );

    case([dead(), default()], (0, 0, 0.0, 3, 0, &[]));
  }
}
