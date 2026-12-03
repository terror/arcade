use super::*;

#[derive(Debug, PartialEq, Resource)]
pub(crate) struct Hedge {
  pub(crate) blossoms: HashSet<I16Vec2>,
  pub(crate) leaves: HashSet<I16Vec2>,
  pub(crate) picks: usize,
  pub(crate) target: HashSet<I16Vec2>,
}

impl Hedge {
  const BLOSSOMS: usize = 5;

  const MARGIN: i16 = 2;

  const REACH: f32 = 5.0;

  const STRIDE: usize = 7;

  pub(crate) fn bloom(
    round: Res<Round>,
    time: Res<Time>,
    mut clock: ResMut<Clock>,
    mut hedge: ResMut<Hedge>,
    mut rng: ResMut<Rng>,
  ) {
    if clock.bloom.tick(time.delta()).just_finished() {
      hedge.bud(round.oracle(&mut rng));
    }
  }

  fn bud(&mut self, rng: Option<&mut Rng>) {
    if self.blossoms.len() >= Self::BLOSSOMS {
      return;
    }

    let rim = Garden::GRID
      .cells()
      .filter(|cell| {
        self.target.contains(cell)
          && self.leaves.contains(cell)
          && !self.blossoms.contains(cell)
          && Direction::ALL.into_iter().any(|direction| {
            !self.target.contains(&(*cell + direction.vector()))
          })
      })
      .collect::<Vec<I16Vec2>>();

    if let Some(cell) = self.choose(&rim, rng) {
      self.blossoms.insert(cell);
    }
  }

  fn choose(
    &mut self,
    cells: &[I16Vec2],
    rng: Option<&mut Rng>,
  ) -> Option<I16Vec2> {
    let Some(rng) = rng else {
      self.picks += 1;

      return cells
        .get((self.picks * Self::STRIDE).checked_rem(cells.len())?)
        .copied();
    };

    rng.pick(cells)
  }

  pub(crate) fn clip(&mut self, cells: &[I16Vec2]) {
    for cell in cells {
      self.blossoms.remove(cell);
      self.leaves.remove(cell);
    }
  }

  pub(crate) fn draw(hedge: Res<Hedge>, mut canvas: Single<&mut Canvas>) {
    canvas.0 = hedge.paint();
  }

  fn frontier(&self) -> Vec<I16Vec2> {
    Garden::GRID
      .cells()
      .filter(|cell| {
        !self.leaves.contains(cell)
          && Direction::ALL.into_iter().any(|direction| {
            self.leaves.contains(&(*cell + direction.vector()))
          })
      })
      .collect()
  }

  pub(crate) fn grow(&mut self, count: usize, mut rng: Option<&mut Rng>) {
    let frontier = self.frontier();

    for _ in 0..count {
      if let Some(cell) = self.choose(&frontier, rng.as_deref_mut()) {
        self.leaves.insert(cell);
      }
    }
  }

  pub(crate) fn new(shape: Shape) -> Self {
    let target = shape.cells();

    let leaves = target
      .iter()
      .flat_map(|cell| {
        (-Self::MARGIN..=Self::MARGIN).flat_map(move |y| {
          (-Self::MARGIN..=Self::MARGIN)
            .map(move |x| *cell + I16Vec2::new(x, y))
        })
      })
      .filter(|cell| Garden::GRID.contains(*cell))
      .collect();

    Self {
      blossoms: HashSet::new(),
      leaves,
      picks: 0,
      target,
    }
  }

  pub(crate) fn paint(&self) -> Bitmap {
    let grid = Garden::GRID;

    let size = grid.size.unsigned_abs();

    let mut bitmap = Bitmap::new(
      grid.columns.unsigned_abs() * size,
      grid.rows.unsigned_abs() * size,
    );

    for cell in grid.cells() {
      let left = (cell.x * grid.size).unsigned_abs();

      let top = ((grid.rows - 1 - cell.y) * grid.size).unsigned_abs();

      let inside = self.target.contains(&cell);

      if self.leaves.contains(&cell) {
        let fleck = (cell.x * 3 + cell.y * 5).rem_euclid(4).unsigned_abs();

        bitmap.fill(left, top, size, size, Ink::Jade);
        bitmap.fill(left + 1 + fleck, top + 4 - fleck, 1, 1, Ink::Lime);

        if !self.leaves.contains(&(cell + I16Vec2::Y)) {
          bitmap.fill(left, top, size, 1, Ink::Lime);
        }

        if !self.leaves.contains(&(cell - I16Vec2::Y)) {
          bitmap.fill(left, top + size - 1, size, 1, Ink::Dusk);
        }
      } else if inside {
        bitmap.fill(left + 2, top + 2, 2, 2, Ink::Dusk);
      }

      if self.blossoms.contains(&cell) {
        bitmap.fill(left + 2, top + 1, 2, 4, Ink::Orchid);
        bitmap.fill(left + 1, top + 2, 4, 2, Ink::Orchid);
        bitmap.fill(left + 2, top + 2, 2, 2, Ink::Gold);
      }

      if !inside {
        continue;
      }

      for direction in Direction::ALL {
        if self.target.contains(&(cell + direction.vector())) {
          continue;
        }

        for step in [0, 2, 4] {
          let (x, y) = match direction {
            Direction::Down => (step + 1, size - 1),
            Direction::Left => (0, step),
            Direction::Right => (size - 1, step + 1),
            Direction::Up => (step, 0),
          };

          bitmap.fill(left + x, top + y, 1, 1, Ink::Bone);
        }
      }
    }

    bitmap
  }

  pub(crate) fn score(&self) -> u8 {
    let hits = self.leaves.intersection(&self.target).count();

    let strays = self.leaves.len() - hits;

    u8::try_from(hits.saturating_sub(strays) * 100 / self.target.len().max(1))
      .unwrap_or(u8::MAX)
  }

  pub(crate) fn sprout(
    round: Res<Round>,
    time: Res<Time>,
    mut clock: ResMut<Clock>,
    mut hedge: ResMut<Hedge>,
    mut rng: ResMut<Rng>,
  ) {
    if clock.growth.tick(time.delta()).just_finished() {
      hedge.grow(round.sprouts(), round.oracle(&mut rng));
    }
  }

  pub(crate) fn under(&self, point: Vec2) -> Vec<I16Vec2> {
    Garden::GRID
      .cells()
      .filter(|cell| {
        self.leaves.contains(cell)
          && (Garden::GRID.center(*cell).as_vec2() - point)
            .abs()
            .max_element()
            <= Self::REACH
      })
      .collect()
  }
}

impl Default for Hedge {
  fn default() -> Self {
    Self::new(Shape::Square)
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, std::time::Duration};

  fn sorted(cells: &HashSet<I16Vec2>) -> Vec<(i16, i16)> {
    Garden::GRID
      .cells()
      .filter(|cell| cells.contains(cell))
      .map(|cell| (cell.x, cell.y))
      .collect()
  }

  fn world(number: u8, elapsed: u64) -> World {
    let mut world = World::new();

    let mut time = Time::<()>::default();
    time.advance_by(Duration::from_millis(elapsed));

    world.insert_resource(Round {
      number,
      ..default()
    });

    world.insert_resource(Rng::new(1));
    world.insert_resource(time);
    world.init_resource::<Clock>();
    world.init_resource::<Hedge>();

    world
  }

  #[test]
  fn bloom() {
    #[track_caller]
    fn case(number: u8, elapsed: u64, expected: Vec<(i16, i16)>) {
      let mut world = world(number, elapsed);

      world.run_system_once(Hedge::bloom).unwrap();

      assert_eq!(sorted(&world.resource::<Hedge>().blossoms), expected);
    }

    case(1, 3900, vec![]);
    case(1, 4000, vec![(21, 7)]);
    case(2, 4000, vec![(23, 7)]);
  }

  #[test]
  fn bud() {
    let mut hedge = Hedge::default();

    let counts = [(); 7].map(|()| {
      hedge.bud(None);
      hedge.blossoms.len()
    });

    assert_eq!(
      (counts, sorted(&hedge.blossoms), hedge.picks),
      (
        [1, 2, 3, 4, 5, 5, 5],
        vec![(21, 7), (25, 9), (25, 13), (17, 16), (25, 16)],
        5,
      ),
    );
  }

  #[test]
  fn clip_and_under() {
    #[track_caller]
    fn case(x: f32, y: f32, expected: (Vec<(i16, i16)>, usize, usize)) {
      let mut hedge = Hedge::default();

      hedge.blossoms.insert(I16Vec2::new(14, 7));

      let cells = hedge.under(Vec2::new(x, y));

      hedge.clip(&cells);

      assert_eq!(
        (
          cells.iter().map(|cell| (cell.x, cell.y)).collect(),
          hedge.blossoms.len(),
          hedge.leaves.len(),
        ),
        expected,
      );
    }

    case(-45.0, 39.0, (vec![(12, 18)], 1, 223));
    case(
      -42.0,
      36.0,
      (vec![(12, 17), (13, 17), (12, 18), (13, 18)], 1, 220),
    );
    case(-33.0, -27.0, (vec![(14, 7)], 0, 223));
    case(-100.0, 0.0, (vec![], 1, 224));
  }

  #[test]
  fn draw() {
    let mut world = world(1, 0);

    let canvas = world.spawn(Canvas(Bitmap::new(1, 1))).id();

    world.run_system_once(Hedge::draw).unwrap();

    assert_eq!(
      world.get::<Canvas>(canvas).unwrap().0.size(),
      Vec2::new(240.0, 144.0),
    );
  }

  #[test]
  fn grow() {
    #[track_caller]
    fn case(scripted: bool, expected: (usize, Vec<(i16, i16)>, usize)) {
      let mut hedge = Hedge::default();

      let before = hedge.leaves.clone();

      let frontier = hedge.frontier().len();

      let mut rng = Rng::new(1);

      hedge.grow(3, if scripted { None } else { Some(&mut rng) });

      assert_eq!(
        (
          frontier,
          sorted(&hedge.leaves.difference(&before).copied().collect()),
          hedge.picks,
        ),
        expected,
      );
    }

    case(true, (60, vec![(19, 4), (26, 4), (28, 7)], 3));
    case(false, (60, vec![(21, 4), (28, 7), (17, 19)], 0));
  }

  #[test]
  fn new_and_score() {
    #[track_caller]
    fn case(shape: Shape, expected: (usize, usize, u8)) {
      let hedge = Hedge::new(shape);

      assert_eq!(
        (hedge.leaves.len(), hedge.target.len(), hedge.score()),
        expected,
      );
    }

    case(Shape::Duck, (308, 138, 0));
    case(Shape::Giraffe, (261, 91, 0));
    case(Shape::Mushroom, (288, 144, 0));
    case(Shape::Rabbit, (269, 125, 0));
    case(Shape::Square, (224, 120, 13));
    case(Shape::Teapot, (374, 189, 2));
  }

  #[test]
  fn paint() {
    #[track_caller]
    fn case(trimmed: bool, expected: [usize; 6]) {
      let mut hedge = Hedge::default();

      hedge.blossoms.insert(I16Vec2::new(14, 7));

      if trimmed {
        hedge.leaves.retain(|cell| cell.x > 15);
      }

      let bitmap = hedge.paint();

      assert_eq!(
        [
          Ink::Bone,
          Ink::Dusk,
          Ink::Gold,
          Ink::Jade,
          Ink::Lime,
          Ink::Orchid,
        ]
        .map(|ink| bitmap.pixels().filter(|pixel| pixel.2 == ink).count()),
        expected,
      );
    }

    case(false, [130, 96, 4, 7507, 319, 8]);
    case(true, [130, 148, 4, 5647, 240, 8]);
  }

  #[test]
  fn score() {
    #[track_caller]
    fn case(keep: fn(&I16Vec2) -> bool, expected: u8) {
      let mut hedge = Hedge::default();

      hedge.leaves.retain(keep);

      assert_eq!(hedge.score(), expected);
    }

    case(|_| false, 0);
    case(|cell| cell.y < 17, 40);
    case(
      |cell| (14..26).contains(&cell.x) && (7..17).contains(&cell.y),
      100,
    );
    case(
      |cell| (14..26).contains(&cell.x) && (7..12).contains(&cell.y),
      50,
    );
  }

  #[test]
  fn sprout() {
    #[track_caller]
    fn case(number: u8, elapsed: u64, expected: (usize, usize)) {
      let mut world = world(number, elapsed);

      world.run_system_once(Hedge::sprout).unwrap();

      let hedge = world.resource::<Hedge>();

      assert_eq!((hedge.leaves.len(), hedge.picks), expected);
    }

    case(1, 500, (224, 0));
    case(1, 700, (226, 2));
    case(2, 700, (226, 0));
    case(7, 700, (228, 0));
  }
}
