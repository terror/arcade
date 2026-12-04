use super::*;

#[derive(Clone, Debug, PartialEq, Resource)]
pub(crate) struct Raft {
  pub(crate) arrivals: Vec<Arrival>,
  pub(crate) beats: u32,
  pub(crate) chain: u32,
  pub(crate) critters: Vec<Critter>,
  pub(crate) frog: I16Vec2,
  pub(crate) planks: HashMap<I16Vec2, Option<u8>>,
  pub(crate) score: u32,
  pub(crate) serial: u32,
  pub(crate) shoved: u32,
  pub(crate) splashed: u32,
  pub(crate) sunk: Vec<Critter>,
}

impl Raft {
  const CROWD: usize = 3;

  const FLOOD: u32 = 60;

  const FUSE: u8 = 4;

  const GAP: u32 = 4;

  const HEAVY: f32 = 0.3;

  const JOLT: f32 = 3.0;

  const OPENING: u32 = 12;

  const POINTS: u32 = 10;

  const ROT: u32 = 90;

  const RUSH: u32 = 200;

  const SCRIPT: [(u32, I16Vec2); 2] =
    [(4, I16Vec2::new(4, 8)), (8, I16Vec2::new(4, 0))];

  const SPOIL: [u32; 2] = [4, 2];

  const TURTLES: u32 = 40;

  const WRECK: f32 = 6.0;

  pub(crate) fn advance(
    time: Res<Time>,
    mut commands: Commands,
    mut raft: ResMut<Raft>,
    mut rng: ResMut<Rng>,
    mut shake: ResMut<Shake>,
    mut tempo: ResMut<Tempo>,
  ) {
    if !raft.afloat() {
      return;
    }

    tempo.cooldown.tick(time.delta());
    tempo.idle.tick(time.delta());

    let queued = if tempo.cooldown.is_finished() {
      tempo.queue.pop_front()
    } else {
      None
    };

    let (action, idle) = match queued {
      Some(action) => (action, Tempo::NAP),
      None if tempo.idle.is_finished() => (None, Tempo::DRIFT),
      None => return,
    };

    tempo.cooldown = Tempo::once(Tempo::COOLDOWN);
    tempo.idle = Tempo::once(idle);

    let (frog, planks, splashed) =
      (raft.frog, raft.planks.len(), raft.splashed);

    let perch = raft.beat(action, &mut rng);

    if perch != frog {
      commands.spawn(Sound::Jump);
    }

    if raft.splashed > splashed {
      commands.spawn(Sound::Coin);
    }

    if raft.planks.len() < planks {
      commands.spawn(Sound::Pop);
    }

    if raft.chain > 1 {
      shake.jolt(Self::JOLT);
    }

    if !raft.afloat() {
      commands.spawn(Sound::Hurt);
      shake.jolt(Self::WRECK);
    } else if raft.frog != perch {
      commands.spawn(Sound::Bounce);
    }
  }

  pub(crate) fn afloat(&self) -> bool {
    self.planks.contains_key(&self.frog)
  }

  pub(crate) fn beat(
    &mut self,
    action: Option<Direction>,
    rng: &mut Rng,
  ) -> I16Vec2 {
    let chain = self.chain;

    self.beats += 1;
    self.sunk.clear();

    for critter in &mut self.critters {
      critter.dazed = false;
    }

    if let Some(direction) = action {
      self.hop(direction);
    }

    let perch = self.frog;

    self.crawl();

    if self.afloat() {
      self.land();
      self.decay(rng);

      let arrival = self.forecast(rng);

      self.arrivals.extend(arrival);
    }

    if self.chain == chain {
      self.chain = 0;
    }

    perch
  }

  pub(crate) fn brink(&self) -> bool {
    Direction::ALL.into_iter().any(|direction| {
      !self.planks.contains_key(&(self.frog + direction.vector()))
    })
  }

  fn crawl(&mut self) {
    for index in 0..self.critters.len() {
      let critter = self.critters[index];

      if critter.resting(self.beats) {
        continue;
      }

      for step in critter.steps(self.frog) {
        let target = critter.cell + step;

        if target == self.frog {
          if self.index(target + step).is_none() {
            self.frog = target + step;
          }

          break;
        }

        if self.planks.contains_key(&target) && self.index(target).is_none() {
          self.critters[index].cell = target;
          break;
        }
      }

      if !self.afloat() {
        return;
      }
    }
  }

  fn decay(&mut self, rng: &mut Rng) {
    for cell in Board::GRID.cells() {
      let Some(Some(fuse)) = self.planks.get_mut(&cell) else {
        continue;
      };

      *fuse = fuse.saturating_sub(1);

      if *fuse > 0 {
        continue;
      }

      self.planks.remove(&cell);

      if let Some(index) = self.index(cell) {
        self.sink(index, Self::POINTS);
      }
    }

    let [slow, fast] = Self::SPOIL;

    let period = if self.beats < Self::RUSH { slow } else { fast };

    if self.beats < Self::ROT || !self.beats.is_multiple_of(period) {
      return;
    }

    let rim = self
      .rim()
      .filter(|cell| self.planks.get(cell) == Some(&None))
      .collect::<Vec<I16Vec2>>();

    if let Some(cell) = rng.pick(&rim) {
      self.planks.insert(cell, Some(Self::FUSE));
    }
  }

  fn forecast(&self, rng: &mut Rng) -> Option<Arrival> {
    let landing = self.beats + 1;

    if let Some((_, cell)) =
      Self::SCRIPT.into_iter().find(|(beat, _)| *beat == landing)
    {
      return Some(Arrival {
        cell,
        kind: Kind::Crab,
      });
    }

    if landing < Self::OPENING
      || !(landing - Self::OPENING).is_multiple_of(Self::gap(landing))
    {
      return None;
    }

    let cells = self
      .rim()
      .filter(|cell| self.vacant(*cell))
      .collect::<Vec<I16Vec2>>();

    let cell = rng.pick(&cells)?;

    let kind = if landing >= Self::TURTLES && rng.roll() < Self::HEAVY {
      Kind::Turtle
    } else {
      Kind::Crab
    };

    Some(Arrival { cell, kind })
  }

  fn gap(landing: u32) -> u32 {
    Self::GAP - (landing / Self::FLOOD).min(Self::GAP - 1)
  }

  fn hop(&mut self, direction: Direction) {
    let step = direction.vector();

    let target = self.frog + step;

    let line = self.line(target, step);

    let turtles = line
      .iter()
      .filter(|index| self.critters[**index].kind == Kind::Turtle)
      .count();

    if !self.planks.contains_key(&target)
      || line.len() > Self::CROWD
      || turtles > 1
    {
      return;
    }

    for index in &line {
      let critter = &mut self.critters[*index];
      critter.cell += step;
      critter.dazed = true;
    }

    self.frog = target;
    self.shoved += u32::try_from(line.len()).unwrap_or_default();

    let overboard = line
      .last()
      .copied()
      .filter(|index| !self.planks.contains_key(&self.critters[*index].cell));

    if let Some(index) = overboard {
      self.chain += 1;

      self.sink(
        index,
        Self::POINTS * self.chain * u32::try_from(line.len()).unwrap_or(1),
      );
    }
  }

  fn index(&self, cell: I16Vec2) -> Option<usize> {
    self
      .critters
      .iter()
      .position(|critter| critter.cell == cell)
  }

  pub(crate) fn judge(
    raft: Res<Raft>,
    time: Res<Time>,
    mut next: ResMut<NextState<Phase>>,
    mut outcome: ResMut<Outcome>,
    mut tempo: ResMut<Tempo>,
  ) {
    if !raft.afloat() && tempo.sink.tick(time.delta()).just_finished() {
      outcome.0 = "SPLASH".into();
      next.set(Phase::Over);
    }
  }

  fn land(&mut self) {
    for arrival in mem::take(&mut self.arrivals) {
      if !self.planks.contains_key(&arrival.cell) {
        continue;
      }

      if arrival.cell == self.frog || self.index(arrival.cell).is_some() {
        self.arrivals.push(arrival);
        continue;
      }

      self.serial += 1;

      self.critters.push(Critter {
        cell: arrival.cell,
        dazed: false,
        id: self.serial,
        kind: arrival.kind,
      });
    }
  }

  fn line(&self, start: I16Vec2, step: I16Vec2) -> Vec<usize> {
    (0..Board::GRID.columns)
      .map_while(|offset| self.index(start + step * offset))
      .collect()
  }

  fn rim(&self) -> impl Iterator<Item = I16Vec2> + '_ {
    Board::GRID.cells().filter(|cell| {
      self.planks.contains_key(cell)
        && Direction::ALL.into_iter().any(|direction| {
          !self.planks.contains_key(&(*cell + direction.vector()))
        })
    })
  }

  fn sink(&mut self, index: usize, points: u32) {
    let critter = self.critters.remove(index);

    self.score += points;
    self.splashed += 1;
    self.sunk.push(critter);
  }

  fn vacant(&self, cell: I16Vec2) -> bool {
    cell != self.frog
      && self.index(cell).is_none()
      && self.planks.get(&cell) == Some(&None)
      && self.arrivals.iter().all(|arrival| arrival.cell != cell)
  }
}

impl Default for Raft {
  fn default() -> Self {
    Self {
      arrivals: Vec::new(),
      beats: 0,
      chain: 0,
      critters: vec![Critter {
        cell: I16Vec2::new(7, 4),
        dazed: false,
        id: 0,
        kind: Kind::Crab,
      }],
      frog: I16Vec2::new(4, 4),
      planks: Board::GRID.cells().map(|cell| (cell, None)).collect(),
      score: 0,
      serial: 0,
      shoved: 0,
      splashed: 0,
      sunk: Vec::new(),
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, std::time::Duration};

  const CRAB: Kind = Kind::Crab;

  const TURTLE: Kind = Kind::Turtle;

  fn raft(frog: (i16, i16), critters: &[(i16, i16, Kind)]) -> Raft {
    Raft {
      critters: (0..)
        .zip(critters)
        .map(|(id, (x, y, kind))| Critter {
          cell: I16Vec2::new(*x, *y),
          dazed: false,
          id,
          kind: *kind,
        })
        .collect(),
      frog: I16Vec2::new(frog.0, frog.1),
      ..default()
    }
  }

  fn cells(raft: &Raft) -> Vec<(i16, i16)> {
    raft
      .critters
      .iter()
      .map(|critter| (critter.cell.x, critter.cell.y))
      .collect()
  }

  fn world(frog: i16, queue: &[Option<Direction>], elapsed: u64) -> World {
    let mut world = World::new();

    let mut time = Time::<()>::default();
    time.advance_by(Duration::from_millis(elapsed));

    world.insert_resource(raft((frog, 4), &[(7, 4, CRAB)]));
    world.insert_resource(time);

    world.insert_resource(Tempo {
      queue: queue.iter().copied().collect(),
      ..default()
    });

    world.insert_resource(Rng::new(1));
    world.init_resource::<NextState<Phase>>();
    world.init_resource::<Outcome>();
    world.init_resource::<Shake>();

    world
  }

  #[test]
  fn advance() {
    #[track_caller]
    fn case(
      frog: i16,
      queue: &[Option<Direction>],
      elapsed: u64,
      expected: (u32, i16, usize, f32),
    ) {
      let mut world = world(frog, queue, elapsed);

      world.run_system_once(Raft::advance).unwrap();

      let raft = world.resource::<Raft>();

      let tempo = world.resource::<Tempo>();

      assert_eq!(
        (
          raft.beats,
          raft.frog.x,
          tempo.queue.len(),
          tempo.idle.duration().as_secs_f32(),
        ),
        expected,
      );
    }

    case(4, &[], 150, (0, 4, 0, 6.0));
    case(4, &[Some(Direction::Left)], 50, (0, 4, 1, 6.0));
    case(4, &[Some(Direction::Left), None], 150, (1, 3, 1, 6.0));
    case(4, &[], 6000, (1, 4, 0, 1.0));
    case(-1, &[None], 6000, (0, -1, 1, 6.0));
  }

  #[test]
  fn brink() {
    #[track_caller]
    fn case(frog: (i16, i16), expected: bool) {
      assert_eq!(raft(frog, &[]).brink(), expected);
    }

    case((4, 4), false);
    case((8, 4), true);
    case((-1, 4), true);
  }

  #[test]
  fn crawl() {
    #[track_caller]
    fn case(
      beats: u32,
      frog: (i16, i16),
      critters: &[(i16, i16, Kind)],
      expected: ((i16, i16), &[(i16, i16)]),
    ) {
      let mut raft = Raft {
        beats,
        ..raft(frog, critters)
      };

      raft.crawl();

      assert_eq!(
        ((raft.frog.x, raft.frog.y), cells(&raft).as_slice()),
        expected
      );
    }

    case(0, (4, 4), &[(7, 4, CRAB)], ((4, 4), &[(6, 4)]));
    case(0, (4, 4), &[(4, 7, CRAB)], ((4, 4), &[(4, 6)]));
    case(0, (4, 4), &[(6, 6, CRAB)], ((4, 4), &[(5, 6)]));
    case(
      0,
      (4, 4),
      &[(6, 5, CRAB), (5, 5, CRAB)],
      ((4, 4), &[(6, 4), (4, 5)]),
    );
    case(0, (4, 4), &[(5, 4, CRAB)], ((3, 4), &[(5, 4)]));
    case(
      0,
      (4, 4),
      &[(5, 4, CRAB), (3, 4, CRAB)],
      ((4, 4), &[(5, 4), (3, 4)]),
    );
    case(1, (4, 4), &[(7, 4, TURTLE)], ((4, 4), &[(7, 4)]));
    case(2, (4, 4), &[(7, 4, TURTLE)], ((4, 4), &[(6, 4)]));
    case(
      0,
      (0, 4),
      &[(1, 4, CRAB), (3, 4, CRAB)],
      ((-1, 4), &[(1, 4), (3, 4)]),
    );
  }

  #[test]
  fn cues() {
    #[track_caller]
    fn case(raft: Raft, action: Option<Direction>, expected: &[Sound]) {
      let mut world = world(4, &[action], 150);

      world.insert_resource(raft);

      world.run_system_once(Raft::advance).unwrap();

      assert_eq!(
        world
          .query::<&Sound>()
          .iter(&world)
          .copied()
          .collect::<Vec<Sound>>(),
        expected,
      );
    }

    let mut rotten = raft((4, 4), &[]);
    rotten.planks.insert(I16Vec2::ZERO, Some(1));

    case(
      raft((4, 4), &[(7, 4, CRAB)]),
      Some(Direction::Left),
      &[Sound::Jump],
    );
    case(
      raft((6, 4), &[(7, 4, CRAB), (8, 4, CRAB)]),
      Some(Direction::Right),
      &[Sound::Jump, Sound::Coin],
    );
    case(rotten, None, &[Sound::Pop]);
    case(raft((4, 4), &[(5, 4, CRAB)]), None, &[Sound::Bounce]);
    case(raft((0, 4), &[(1, 4, CRAB)]), None, &[Sound::Hurt]);
  }

  #[test]
  fn decay() {
    #[track_caller]
    fn case(
      beats: u32,
      fuse: Option<u8>,
      expected: (usize, usize, usize, u32, u32, bool),
    ) {
      let mut raft = Raft {
        beats,
        ..raft((8, 8), &[(0, 0, CRAB)])
      };

      for cell in [I16Vec2::new(0, 0), I16Vec2::new(8, 8)] {
        raft.planks.insert(cell, fuse);
      }

      raft.decay(&mut Rng::new(1));

      assert_eq!(
        (
          raft.planks.len(),
          raft.planks.values().flatten().count(),
          raft.sunk.len(),
          raft.splashed,
          raft.score,
          raft.afloat(),
        ),
        expected,
      );
    }

    case(0, Some(2), (81, 2, 0, 0, 0, true));
    case(0, Some(1), (79, 0, 1, 1, 10, false));
    case(91, None, (81, 0, 0, 0, 0, true));
    case(92, None, (81, 1, 0, 0, 0, true));
    case(202, None, (81, 1, 0, 0, 0, true));
  }

  #[test]
  fn forecast() {
    #[track_caller]
    fn case(beats: u32, seed: u32, expected: Option<(i16, i16, Kind)>) {
      let raft = Raft { beats, ..default() };

      assert_eq!(
        raft.forecast(&mut Rng::new(seed)).map(|arrival| (
          arrival.cell.x,
          arrival.cell.y,
          arrival.kind
        )),
        expected,
      );
    }

    case(0, 1, None);
    case(3, 1, Some((4, 8, CRAB)));
    case(7, 1, Some((4, 0, CRAB)));
    case(10, 1, None);
    case(11, 1, Some((1, 0, CRAB)));
    case(12, 1, None);
    case(59, 1, Some((1, 0, TURTLE)));
    case(59, 123_456_789, Some((0, 1, CRAB)));
  }

  #[test]
  fn gap() {
    assert_eq!([0, 60, 120, 180, 999].map(Raft::gap), [4, 3, 2, 1, 1]);
  }

  #[test]
  fn hop() {
    #[track_caller]
    fn case(
      frog: i16,
      critters: &[(i16, Kind)],
      expected: (i16, &[i16], u32, u32, u32, u32),
    ) {
      let critters = critters
        .iter()
        .map(|(x, kind)| (*x, 4, *kind))
        .collect::<Vec<(i16, i16, Kind)>>();

      let mut raft = raft((frog, 4), &critters);

      raft.hop(Direction::Right);

      assert_eq!(
        (
          raft.frog.x,
          raft
            .critters
            .iter()
            .map(|critter| critter.cell.x)
            .collect::<Vec<i16>>()
            .as_slice(),
          raft.splashed,
          raft.score,
          raft.chain,
          raft.shoved,
        ),
        expected,
      );
    }

    case(3, &[], (4, &[], 0, 0, 0, 0));
    case(8, &[], (8, &[], 0, 0, 0, 0));
    case(3, &[(5, CRAB)], (4, &[5], 0, 0, 0, 0));
    case(
      3,
      &[(4, CRAB), (5, TURTLE), (6, CRAB)],
      (4, &[5, 6, 7], 0, 0, 0, 3),
    );
    case(
      3,
      &[(4, CRAB), (5, CRAB), (6, CRAB), (7, CRAB)],
      (3, &[4, 5, 6, 7], 0, 0, 0, 0),
    );
    case(3, &[(4, TURTLE), (5, TURTLE)], (3, &[4, 5], 0, 0, 0, 0));
    case(6, &[(7, CRAB), (8, CRAB)], (7, &[8], 1, 20, 1, 2));
  }

  #[test]
  fn judge() {
    #[track_caller]
    fn case(frog: i16, elapsed: u64, expected: (&str, bool)) {
      let mut world = world(frog, &[], elapsed);

      world.run_system_once(Raft::judge).unwrap();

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

    case(4, 600, ("", false));
    case(-1, 100, ("", false));
    case(-1, 600, ("SPLASH", true));
  }

  #[test]
  fn land() {
    let mut raft = raft((4, 4), &[(0, 0, CRAB)]);

    raft.planks.remove(&I16Vec2::new(8, 0));

    raft.arrivals = [(0, 0), (4, 4), (8, 0), (8, 8)]
      .into_iter()
      .map(|(x, y)| Arrival {
        cell: I16Vec2::new(x, y),
        kind: TURTLE,
      })
      .collect();

    raft.land();

    assert_eq!(
      (
        raft
          .arrivals
          .iter()
          .map(|arrival| (arrival.cell.x, arrival.cell.y))
          .collect::<Vec<(i16, i16)>>(),
        raft.critters.last().copied(),
      ),
      (
        vec![(0, 0), (4, 4)],
        Some(Critter {
          cell: I16Vec2::new(8, 8),
          dazed: false,
          id: 1,
          kind: TURTLE,
        }),
      ),
    );
  }

  #[test]
  fn opening() {
    #[track_caller]
    fn case(
      actions: &[Option<Direction>],
      frog: (i16, i16),
      critters: &[(i16, i16)],
      tally: (u32, u32, bool),
    ) {
      let mut raft = Raft::default();

      let mut rng = Rng::new(1);

      for action in actions {
        raft.beat(*action, &mut rng);
      }

      assert_eq!(
        (
          (raft.frog.x, raft.frog.y),
          cells(&raft).as_slice(),
          (raft.splashed, raft.score, raft.afloat()),
        ),
        (frog, critters, tally),
      );
    }

    case(&[], (4, 4), &[(7, 4)], (0, 0, true));
    case(&[Some(Direction::Left)], (3, 4), &[(6, 4)], (0, 0, true));
    case(
      &[Some(Direction::Right); 3],
      (7, 4),
      &[(8, 4)],
      (0, 0, true),
    );
    case(
      &[Some(Direction::Right); 4],
      (8, 4),
      &[(4, 8)],
      (1, 10, true),
    );
    case(&[None; 10], (0, 4), &[(1, 4), (1, 5), (3, 1)], (0, 0, true));
    case(
      &[None; 11],
      (-1, 4),
      &[(1, 4), (1, 5), (3, 1)],
      (0, 0, false),
    );
  }

  #[test]
  fn rim() {
    let mut raft = Raft::default();

    raft.planks.remove(&I16Vec2::new(0, 0));

    assert_eq!(
      (
        raft.rim().count(),
        raft.rim().any(|cell| cell == I16Vec2::new(0, 0)),
        raft.vacant(I16Vec2::new(4, 4)),
        raft.vacant(I16Vec2::new(7, 4)),
        raft.vacant(I16Vec2::new(0, 0)),
        raft.vacant(I16Vec2::new(8, 8)),
      ),
      (31, false, false, false, false, true),
    );
  }
}
