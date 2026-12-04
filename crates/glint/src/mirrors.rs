use super::*;

#[derive(Debug, PartialEq, Resource)]
pub(crate) struct Mirrors {
  beam: Beam,
  tilts: HashMap<I16Vec2, Tilt>,
}

impl Mirrors {
  pub(crate) const ENTRY: I16Vec2 = I16Vec2::new(0, 4);

  const LAYOUT: [&str; 8] = [
    r"/...\.\./..\",
    r"../.././.\..",
    r"...\......./",
    r"/.\./.\.../.",
    r"...\....\..\",
    r"\....\./../.",
    r".././.\....\",
    r".\...\..\.\.",
  ];

  pub(crate) fn beam(&self) -> &Beam {
    &self.beam
  }

  pub(crate) fn cells(&self) -> impl Iterator<Item = I16Vec2> {
    self.tilts.keys().copied()
  }

  pub(crate) fn draw(
    mirrors: Res<Mirrors>,
    mut canvas: Single<&mut Canvas>,
  ) -> Result<(), BevyError> {
    canvas.0 = mirrors.paint()?;

    Ok(())
  }

  pub(crate) fn flip(&mut self, cell: I16Vec2) -> bool {
    let Some(tilt) = self.tilts.get_mut(&cell) else {
      return false;
    };

    *tilt = tilt.flipped();

    self.beam = Beam::trace(&self.tilts);

    true
  }

  pub(crate) fn glimpse(&self, cell: I16Vec2) -> Option<Beam> {
    let mut tilts = self.tilts.clone();

    let tilt = tilts.get_mut(&cell)?;

    *tilt = tilt.flipped();

    Some(Beam::trace(&tilts))
  }

  pub(crate) fn new(tilts: HashMap<I16Vec2, Tilt>) -> Self {
    Self {
      beam: Beam::trace(&tilts),
      tilts,
    }
  }

  pub(crate) fn paint(&self) -> Result<Bitmap> {
    let mut bitmap = Bitmap::new(Screen::WIDTH, Screen::HEIGHT);

    for pair in self.beam.points.windows(2) {
      let [from, to] = *pair else {
        continue;
      };

      let offset = if from.x == to.x {
        I16Vec2::NEG_X
      } else {
        I16Vec2::Y
      };

      bitmap.line(from, to, Ink::Gold);
      bitmap.line(from + offset, to + offset, Ink::Gold);
    }

    let [fall, rise] = [Tilt::Fall.bitmap()?, Tilt::Rise.bitmap()?];

    for (cell, tilt) in &self.tilts {
      let center = House::GRID.center(*cell);

      let mirror = match tilt {
        Tilt::Fall => &fall,
        Tilt::Rise => &rise,
      };

      bitmap.stamp(mirror, center.x, center.y);
    }

    let spark = Beam::spark()?;

    let turns = self.beam.points.len().saturating_sub(2);

    for point in self.beam.points.iter().skip(1).take(turns) {
      bitmap.stamp(&spark, point.x, point.y);
    }

    Ok(bitmap)
  }

  pub(crate) fn reach(&self) -> HashSet<I16Vec2> {
    let mut seen = HashSet::<(I16Vec2, I16Vec2)>::new();

    let mut pending = vec![(Self::ENTRY, Direction::Right)];

    while let Some((cell, heading)) = pending.pop() {
      if !House::GRID.contains(cell) || !seen.insert((cell, heading.vector())) {
        continue;
      }

      if self.tilts.contains_key(&cell) {
        for tilt in Tilt::ALL {
          let turned = tilt.reflect(heading);
          pending.push((cell + turned.vector(), turned));
        }
      } else {
        pending.push((cell + heading.vector(), heading));
      }
    }

    seen
      .into_iter()
      .map(|(cell, _)| cell)
      .filter(|cell| !self.tilts.contains_key(cell))
      .collect()
  }
}

impl Default for Mirrors {
  fn default() -> Self {
    Self::new(
      Self::LAYOUT
        .iter()
        .rev()
        .zip(0..)
        .flat_map(|(line, row)| {
          line.chars().zip(0..).filter_map(move |(symbol, column)| {
            Some((I16Vec2::new(column, row), Tilt::parse(symbol)?))
          })
        })
        .collect(),
    )
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn draw() {
    let mut world = World::new();

    world.init_resource::<Mirrors>();

    let canvas = world.spawn(Canvas(Bitmap::new(1, 1))).id();

    world
      .run_system_once::<_, Result<(), BevyError>, _>(Mirrors::draw)
      .unwrap()
      .unwrap();

    let bitmap = &world.get::<Canvas>(canvas).unwrap().0;

    assert_eq!(
      (bitmap.size(), bitmap.pixels().count()),
      (Vec2::new(320.0, 240.0), 2156),
    );
  }

  #[test]
  fn flip() {
    #[track_caller]
    fn case(cell: (i16, i16), expected: (bool, usize, [bool; 2])) {
      let mut mirrors = Mirrors::default();

      let flipped = mirrors.flip(I16Vec2::new(cell.0, cell.1));

      assert_eq!(
        (
          flipped,
          mirrors.beam().cells.len(),
          [I16Vec2::new(3, 2), I16Vec2::new(4, 5)]
            .map(|cell| mirrors.beam().lights(cell)),
        ),
        expected,
      );
    }

    case((1, 4), (false, 19, [false, true]));
    case((0, 4), (true, 13, [true, false]));
    case((0, 7), (true, 4, [false, false]));
  }

  #[test]
  fn paint() {
    let bitmap = Mirrors::new([(Mirrors::ENTRY, Tilt::Fall)].into())
      .paint()
      .unwrap();

    assert_eq!(
      [Ink::Gold, Ink::Bone, Ink::Aqua, Ink::Azure, Ink::Mist].map(|ink| {
        bitmap
          .pixels()
          .filter(|(_, _, pixel)| *pixel == ink)
          .count()
      }),
      [254, 14, 9, 9, 4],
    );
  }

  #[test]
  fn reach() {
    #[track_caller]
    fn case(tilts: &[(i16, i16)], expected: usize) {
      let mirrors = Mirrors::new(
        tilts
          .iter()
          .map(|(x, y)| (I16Vec2::new(*x, *y), Tilt::Rise))
          .collect(),
      );

      assert_eq!(mirrors.reach().len(), expected);
    }

    case(&[], 12);
    case(&[(11, 4)], 18);
    assert_eq!(Mirrors::default().reach().len(), 65);
  }
}
