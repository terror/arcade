use super::*;

#[derive(Debug, PartialEq, Resource)]
pub(crate) struct Sower {
  pub(crate) sown: u16,
  pub(crate) timer: Timer,
}

impl Sower {
  const CHANCE: f32 = 0.3;

  const CROWD: usize = 7;

  const FRET: f32 = 0.2;

  const HASTE: f32 = 0.08;

  const NERVE: f32 = 6.0;

  const OPENING: f32 = 0.5;

  const PACE: f32 = 4.0;

  const PATIENCE: f32 = 12.0;

  const ROOM: usize = 3;

  const RUSH: f32 = 1.6;

  const SCORCH: f32 = 2.0;

  pub(crate) const SCRIPT: [I16Vec2; 4] = [
    I16Vec2::new(3, 2),
    I16Vec2::new(4, 5),
    I16Vec2::new(7, 5),
    I16Vec2::new(9, 2),
  ];

  const SPORES: u16 = 6;

  const SPREAD: usize = 6;

  fn capacity(&self) -> usize {
    (Self::ROOM + usize::from(self.sown) / Self::SPREAD).min(Self::CROWD)
  }

  fn choose(
    &self,
    mirrors: &Mirrors,
    taken: &HashSet<I16Vec2>,
    rng: &mut Rng,
  ) -> Option<(I16Vec2, Kind)> {
    if let Some(cell) = Self::SCRIPT.get(usize::from(self.sown)) {
      return Some((*cell, Kind::Seedling));
    }

    if taken.len() >= self.capacity() {
      return None;
    }

    let kind = if self.sown >= Self::SPORES && rng.roll() < Self::CHANCE {
      Kind::Mushroom
    } else {
      Kind::Seedling
    };

    let reach = mirrors.reach();

    let cells = House::GRID
      .cells()
      .filter(|cell| {
        reach.contains(cell)
          && !taken.contains(cell)
          && (kind.sunny() || !mirrors.beam().lights(*cell))
      })
      .collect::<Vec<I16Vec2>>();

    Some((rng.pick(&cells)?, kind))
  }

  fn interval(&self) -> f32 {
    (Self::PACE - Self::HASTE * self.stage()).max(Self::RUSH)
  }

  fn patience(&self, kind: Kind) -> f32 {
    match kind {
      Kind::Mushroom => Self::SCORCH,
      Kind::Seedling => {
        (Self::PATIENCE - Self::FRET * self.stage()).max(Self::NERVE)
      }
    }
  }

  pub(crate) fn sow(
    mirrors: Res<Mirrors>,
    plots: Query<&Plot>,
    skin: Res<Skin>,
    time: Res<Time>,
    mut commands: Commands,
    mut rng: ResMut<Rng>,
    mut sower: ResMut<Sower>,
  ) {
    if !sower.timer.tick(time.delta()).is_finished() {
      return;
    }

    let taken = plots
      .iter()
      .map(|plot| plot.0)
      .collect::<HashSet<I16Vec2>>();

    let Some((cell, kind)) = sower.choose(&mirrors, &taken, &mut rng) else {
      return;
    };

    let plant = Plant::new(kind, sower.patience(kind));

    let position = House::GRID.center(cell).as_vec2();

    Burst::spawn(&mut commands, position, Ink::Lime, 4);

    commands.spawn(Sound::Pop);

    commands.spawn((
      plant,
      Plot(cell),
      skin.pose(plant.look()),
      Transform::from_translation(position.extend(2.0)),
    ));

    sower.sown = sower.sown.saturating_add(1);
    sower.timer = Timer::from_seconds(sower.interval(), TimerMode::Once);
  }

  fn stage(&self) -> f32 {
    f32::from(self.sown.saturating_sub(Self::SPORES - 2))
  }
}

impl Default for Sower {
  fn default() -> Self {
    Self {
      sown: 0,
      timer: Timer::from_seconds(Self::OPENING, TimerMode::Once),
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, std::time::Duration};

  fn sower(sown: u16) -> Sower {
    Sower { sown, ..default() }
  }

  #[test]
  fn choose() {
    let mirrors = Mirrors::default();

    let taken = HashSet::from([I16Vec2::new(0, 5), I16Vec2::new(0, 6)]);

    let mut rng = Rng::new(1);

    let mut kinds = HashSet::new();

    for _ in 0..200 {
      let (cell, kind) = sower(50).choose(&mirrors, &taken, &mut rng).unwrap();

      kinds.insert(kind);

      assert_eq!(
        (
          mirrors.reach().contains(&cell),
          taken.contains(&cell),
          kind.sunny() || !mirrors.beam().lights(cell),
        ),
        (true, false, true),
      );
    }

    assert_eq!(kinds, HashSet::from(Kind::ALL));
  }

  #[test]
  fn pace() {
    #[track_caller]
    fn case(sown: u16, expected: (usize, f32, f32, f32)) {
      let sower = sower(sown);

      assert_eq!(
        (
          sower.capacity(),
          sower.interval(),
          sower.patience(Kind::Seedling),
          sower.patience(Kind::Mushroom),
        ),
        expected,
      );
    }

    case(0, (3, 4.0, 12.0, 2.0));
    case(4, (3, 4.0, 12.0, 2.0));
    case(14, (5, 3.2, 10.0, 2.0));
    case(100, (7, 1.6, 6.0, 2.0));
  }

  #[test]
  fn sow() {
    #[track_caller]
    fn case(
      sown: u16,
      elapsed: u64,
      crowd: i16,
      plants: &[(i16, i16, Kind, f32)],
      expected: (u16, f32),
      cues: &[Sound],
    ) {
      let mut world = World::new();

      let mut time = Time::<()>::default();
      time.advance_by(Duration::from_millis(elapsed));

      world.insert_resource(Rng::new(1));
      world.insert_resource(sower(sown));
      world.insert_resource(time);
      world.init_resource::<Mirrors>();
      world.init_resource::<Skin>();

      for column in 0..crowd {
        world.spawn(Plot(I16Vec2::new(column, 3)));
      }

      world.run_system_once(Sower::sow).unwrap();

      assert_eq!(
        world
          .query::<&Sound>()
          .iter(&world)
          .copied()
          .collect::<Vec<Sound>>(),
        cues,
      );

      let sprouts = world
        .query::<(&Plot, &Plant, &Sprite)>()
        .iter(&world)
        .map(|(plot, plant, _)| {
          (plot.0.x, plot.0.y, plant.kind, plant.patience)
        })
        .collect::<Vec<(i16, i16, Kind, f32)>>();

      let sower = world.resource::<Sower>();

      assert_eq!(
        (
          sprouts.as_slice(),
          (sower.sown, sower.timer.duration().as_secs_f32()),
        ),
        (plants, expected),
      );
    }

    case(0, 400, 0, &[], (0, 0.5), &[]);
    case(
      0,
      500,
      0,
      &[(3, 2, Kind::Seedling, 12.0)],
      (1, 4.0),
      &[Sound::Pop],
    );
    case(
      1,
      500,
      3,
      &[(4, 5, Kind::Seedling, 12.0)],
      (2, 4.0),
      &[Sound::Pop],
    );
    case(4, 500, 3, &[], (4, 0.5), &[]);
    case(
      4,
      500,
      2,
      &[(9, 4, Kind::Seedling, 12.0)],
      (5, 3.92),
      &[Sound::Pop],
    );
    case(
      9,
      500,
      2,
      &[(7, 0, Kind::Mushroom, 2.0)],
      (10, 3.52),
      &[Sound::Pop],
    );
  }
}
