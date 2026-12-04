use super::*;

#[derive(Debug, PartialEq, Resource)]
pub(crate) struct Ice {
  pub(crate) flash: bool,
  pub(crate) ring: i16,
  pub(crate) tiles: HashMap<I16Vec2, Tile>,
}

impl Ice {
  const STEP: f32 = 6.0;

  pub(crate) fn count(&self, tile: Tile) -> usize {
    self.tiles.values().filter(|other| **other == tile).count()
  }

  pub(crate) fn depth(cell: I16Vec2) -> i16 {
    cell
      .min(I16Vec2::new(Sea::GRID.columns, Sea::GRID.rows) - 1 - cell)
      .min_element()
  }

  pub(crate) fn draw(ice: Res<Ice>, mut canvas: Single<&mut Canvas>) {
    canvas.0 = ice.paint();
  }

  pub(crate) fn holes(&self) -> usize {
    Sea::GRID
      .cells()
      .filter(|cell| {
        Self::depth(*cell) >= self.ring && !self.tiles.contains_key(cell)
      })
      .count()
  }

  pub(crate) fn leave(&mut self, cell: I16Vec2) {
    match self.tiles.get(&cell) {
      Some(Tile::Cracked) => {
        self.tiles.remove(&cell);
      }
      Some(Tile::Solid) => {
        self.tiles.insert(cell, Tile::Cracked);
      }
      None => {}
    }
  }

  pub(crate) fn melt(&mut self) {
    let ring = self.ring;

    self.tiles.retain(|cell, _| Self::depth(*cell) != ring);
    self.flash = false;
    self.ring += 1;
  }

  pub(crate) fn paint(&self) -> Bitmap {
    let mut bitmap = Bitmap::new(
      (Sea::GRID.columns * Sea::GRID.size).unsigned_abs(),
      (Sea::GRID.rows * Sea::GRID.size).unsigned_abs(),
    );

    let skins = [false, true]
      .map(|warm| [Tile::Cracked, Tile::Solid].map(|tile| tile.bitmap(warm)));

    for (cell, tile) in &self.tiles {
      let center = Sea::GRID.center(*cell);

      let [cracked, solid] =
        &skins[usize::from(self.flash && Self::depth(*cell) == self.ring)];

      let skin = match tile {
        Tile::Cracked => cracked,
        Tile::Solid => solid,
      };

      bitmap.stamp(skin, center.x, center.y);
    }

    bitmap
  }

  pub(crate) fn pick(
    &self,
    rng: &mut Rng,
    tile: Tile,
    taken: &[I16Vec2],
  ) -> Option<I16Vec2> {
    rng.pick(
      &Sea::GRID
        .cells()
        .filter(|cell| {
          self.tiles.get(cell) == Some(&tile) && !taken.contains(cell)
        })
        .collect::<Vec<I16Vec2>>(),
    )
  }

  pub(crate) fn water(
    &self,
    from: Vec2,
    direction: Vec2,
    reach: f32,
  ) -> Option<Vec2> {
    (1..=16_u8)
      .map(|step| f32::from(step) * Self::STEP)
      .take_while(|distance| *distance <= reach)
      .map(|distance| from + direction * distance)
      .find(|point| {
        Sea::GRID
          .cell(*point)
          .is_none_or(|cell| !self.tiles.contains_key(&cell))
      })
  }
}

impl Default for Ice {
  fn default() -> Self {
    Self {
      flash: false,
      ring: 0,
      tiles: Sea::GRID.cells().map(|cell| (cell, Tile::Solid)).collect(),
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn depth() {
    #[track_caller]
    fn case(column: i16, row: i16, expected: i16) {
      assert_eq!(Ice::depth(I16Vec2::new(column, row)), expected);
    }

    case(0, 5, 0);
    case(20, 6, 0);
    case(3, 1, 1);
    case(9, 12, 0);
    case(10, 6, 6);
    case(15, 6, 5);
  }

  #[test]
  fn draw() {
    let mut world = World::new();

    world.init_resource::<Ice>();

    let canvas = world.spawn(Canvas(Bitmap::new(1, 1))).id();

    world.run_system_once(Ice::draw).unwrap();

    assert_eq!(
      world.get::<Canvas>(canvas).unwrap().0.size(),
      Vec2::new(252.0, 156.0),
    );
  }

  #[test]
  fn leave() {
    let mut ice = Ice::default();

    let counts = [(), (), (), ()].map(|()| {
      ice.leave(Sea::START);
      (
        ice.count(Tile::Cracked),
        ice.count(Tile::Solid),
        ice.holes(),
      )
    });

    assert_eq!(counts, [(1, 272, 0), (0, 272, 1), (0, 272, 1), (0, 272, 1)]);
  }

  #[test]
  fn melt() {
    let mut ice = Ice {
      flash: true,
      ..default()
    };

    ice.leave(I16Vec2::ZERO);
    ice.leave(I16Vec2::ZERO);
    ice.melt();

    assert_eq!(
      (ice.flash, ice.ring, ice.tiles.len(), ice.holes()),
      (false, 1, 209, 0),
    );
  }

  #[test]
  fn paint() {
    #[track_caller]
    fn case(flash: bool, expected: [usize; 2]) {
      let bitmap = Ice {
        flash,
        ring: 6,
        ..default()
      }
      .paint();

      assert_eq!(
        [Ink::Aqua, Ink::Bone].map(|ink| {
          bitmap.pixels().filter(|pixel| pixel.2 == ink).count()
        }),
        expected,
      );
    }

    case(false, [0, 33033]);
    case(true, [900, 32133]);
  }

  #[test]
  fn pick() {
    let cells = [I16Vec2::new(1, 2), I16Vec2::new(3, 4), I16Vec2::new(5, 6)];

    let ice = Ice {
      tiles: [
        (cells[0], Tile::Solid),
        (cells[1], Tile::Solid),
        (cells[2], Tile::Cracked),
      ]
      .into(),
      ..default()
    };

    let mut rng = Rng::new(1);

    assert_eq!(
      [
        ice.pick(&mut rng, Tile::Solid, &cells[..1]),
        ice.pick(&mut rng, Tile::Cracked, &[]),
        ice.pick(&mut rng, Tile::Cracked, &cells),
      ],
      [Some(cells[1]), Some(cells[2]), None],
    );
  }

  #[test]
  fn water() {
    #[track_caller]
    fn case(x: f32, reach: f32, expected: Option<f32>) {
      let mut ice = Ice::default();

      ice.tiles.remove(&Sea::START);

      assert_eq!(
        ice.water(Vec2::new(x, 0.0), Vec2::X, reach),
        expected.map(|x| Vec2::new(x, 0.0)),
      );
    }

    case(20.0, 48.0, None);
    case(100.0, 24.0, None);
    case(100.0, 48.0, Some(130.0));
    case(-30.0, 48.0, Some(-6.0));
  }
}
