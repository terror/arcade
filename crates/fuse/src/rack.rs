use super::*;

#[derive(Clone, Debug, PartialEq, Resource)]
pub(crate) struct Rack(pub(crate) HashMap<I16Vec2, Rocket>);

impl Rack {
  const OPENING: [&str; 6] = [
    ">v<^<v>v", "v>v^>^<<", "^<>N>v^>", ">^<v^v>^", "<v>^<v<v", "^><>^v><",
  ];

  pub(crate) fn draw(
    cursor: Res<Cursor>,
    rack: Res<Rack>,
    skin: Res<Skin>,
    mut anchors: Query<(&Spot, &mut Transform)>,
    mut canvas: Single<&mut Canvas>,
  ) {
    let (width, height) = Yard::SIZE;

    let mut bitmap = Bitmap::new(width, height);

    for (cell, rocket) in &rack.0 {
      if let Some(art) = skin.bitmap(*rocket) {
        let center = Yard::GRID.center(*cell);
        bitmap.stamp(art, center.x, center.y);
      }
    }

    let center = Yard::GRID.center(cursor.0);

    bitmap.stamp(&Skin::cursor(), center.x, center.y);

    canvas.0 = bitmap;

    let Some((cell, rocket)) = rack
      .starter()
      .and_then(|cell| Some((cell, rack.0.get(&cell)?)))
    else {
      return;
    };

    let next = Some(cell + rocket.heading.vector())
      .filter(|next| Yard::GRID.contains(*next))
      .unwrap_or(cell);

    for (spot, mut transform) in &mut anchors {
      let cell = if spot.0 == "next" { next } else { cell };

      transform.translation = Yard::GRID.center(cell).as_vec2().extend(0.0);
    }
  }

  pub(crate) fn opening() -> Self {
    Self::parse(&Self::OPENING)
  }

  pub(crate) fn parse(rows: &[&str]) -> Self {
    Self(
      rows
        .iter()
        .rev()
        .zip(0..)
        .flat_map(|(line, row)| {
          line
            .chars()
            .zip(0..)
            .filter_map(move |(character, column)| {
              let (heading, kind) = match character {
                '<' => (Direction::Left, Kind::Plain),
                '>' => (Direction::Right, Kind::Plain),
                '^' => (Direction::Up, Kind::Plain),
                'v' => (Direction::Down, Kind::Plain),
                'E' => (Direction::Right, Kind::Starter),
                'N' => (Direction::Up, Kind::Starter),
                'S' => (Direction::Down, Kind::Starter),
                'W' => (Direction::Left, Kind::Starter),
                'e' => (Direction::Right, Kind::Fork),
                'n' => (Direction::Up, Kind::Fork),
                's' => (Direction::Down, Kind::Fork),
                'w' => (Direction::Left, Kind::Fork),
                'x' => (Direction::Up, Kind::Dud),
                _ => return None,
              };

              Some((I16Vec2::new(column, row), Rocket { heading, kind }))
            })
        })
        .collect(),
    )
  }

  pub(crate) fn reaction(&self) -> Vec<Launch> {
    let mut rack = self.clone();

    let mut queue = self.starter().into_iter().collect::<VecDeque<I16Vec2>>();

    let mut lit = queue.iter().copied().collect::<HashSet<I16Vec2>>();

    let mut launches = Vec::new();

    while let Some(cell) = queue.pop_front() {
      let Some(rocket) = rack.0.remove(&cell) else {
        continue;
      };

      let flights = rocket
        .prongs()
        .into_iter()
        .map(|heading| rack.trace(cell, heading))
        .collect::<Vec<Flight>>();

      for flight in &flights {
        if !flight.dud
          && rack.0.contains_key(&flight.to)
          && lit.insert(flight.to)
        {
          queue.push_back(flight.to);
        }
      }

      launches.push(Launch { cell, flights });
    }

    launches
  }

  pub(crate) fn refill(
    &mut self,
    launches: &[Launch],
    rng: &mut Rng,
    round: u16,
  ) {
    let starter = launches.last().map(|launch| launch.cell);

    for launch in launches {
      let soaked = launch
        .flights
        .iter()
        .filter(|flight| flight.dud)
        .map(|flight| flight.to);

      for cell in iter::once(launch.cell).chain(soaked) {
        let rocket = if Some(cell) == starter {
          Rocket {
            heading: Rocket::heading(rng),
            kind: Kind::Starter,
          }
        } else {
          Rocket::deal(rng, round)
        };

        self.0.insert(cell, rocket);
      }
    }
  }

  pub(crate) fn rotate(&mut self, cell: I16Vec2) {
    if let Some(rocket) = self
      .0
      .get_mut(&cell)
      .filter(|rocket| rocket.kind != Kind::Dud)
    {
      *rocket = rocket.turned();
    }
  }

  pub(crate) fn starter(&self) -> Option<I16Vec2> {
    Yard::GRID.cells().find(|cell| {
      self
        .0
        .get(cell)
        .is_some_and(|rocket| rocket.kind == Kind::Starter)
    })
  }

  fn trace(&self, from: I16Vec2, heading: Direction) -> Flight {
    let to = (1..=Yard::GRID.columns.max(Yard::GRID.rows))
      .map(|step| from + heading.vector() * step)
      .find(|cell| !Yard::GRID.contains(*cell) || self.0.contains_key(cell))
      .unwrap_or(from);

    Flight {
      dud: self
        .0
        .get(&to)
        .is_some_and(|rocket| rocket.kind == Kind::Dud),
      heading,
      to,
    }
  }
}

impl Default for Rack {
  fn default() -> Self {
    Self::opening()
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  fn launch(
    cell: (i16, i16),
    flights: &[(bool, Direction, (i16, i16))],
  ) -> Launch {
    Launch {
      cell: I16Vec2::new(cell.0, cell.1),
      flights: flights
        .iter()
        .map(|(dud, heading, to)| Flight {
          dud: *dud,
          heading: *heading,
          to: I16Vec2::new(to.0, to.1),
        })
        .collect(),
    }
  }

  #[test]
  fn draw() {
    let mut world = World::new();

    let mut images = Assets::<Image>::default();

    world.insert_resource(Skin::new(&mut images).unwrap());
    world.insert_resource(Rack::parse(&["^"]));
    world.insert_resource(Cursor(I16Vec2::new(3, 3)));

    let canvas = world.spawn(Canvas(Bitmap::new(1, 1))).id();

    world.run_system_once(Rack::draw).unwrap();

    let bitmap = &world.get::<Canvas>(canvas).unwrap().0;

    assert_eq!(
      (bitmap.width(), bitmap.height(), bitmap.pixels().count()),
      (192, 144, 168),
    );
  }

  #[test]
  fn draw_anchors() {
    #[track_caller]
    fn case(rows: &[&str], expected: [Vec3; 2]) {
      let mut world = World::new();

      world.insert_resource(Rack::parse(rows));
      world.init_resource::<Cursor>();
      world.init_resource::<Skin>();

      world.spawn(Canvas(Bitmap::new(1, 1)));

      let anchors = ["next", "starter"]
        .map(|name| world.spawn((Spot(name), Transform::default())).id());

      world.run_system_once(Rack::draw).unwrap();

      assert_eq!(
        anchors.map(|anchor| {
          world.get::<Transform>(anchor).unwrap().translation
        }),
        expected,
      );
    }

    case(&[">>"], [Vec3::ZERO; 2]);
    case(
      &["E>"],
      [Vec3::new(-60.0, -60.0, 0.0), Vec3::new(-84.0, -60.0, 0.0)],
    );
    case(&["W>"], [Vec3::new(-84.0, -60.0, 0.0); 2]);
  }

  #[test]
  fn opening() {
    #[track_caller]
    fn case(turn: Option<(i16, i16)>, expected: usize) {
      let mut rack = Rack::opening();

      if let Some((column, row)) = turn {
        rack.rotate(I16Vec2::new(column, row));
      }

      assert_eq!((rack.0.len(), rack.reaction().len()), (48, expected));
    }

    case(None, 3);
    case(Some((3, 3)), 6);
    case(Some((3, 4)), 9);
  }

  #[test]
  fn reaction() {
    #[track_caller]
    fn case(rows: &[&str], expected: &[Launch]) {
      assert_eq!(Rack::parse(rows).reaction(), expected);
    }

    case(&[">>"], &[]);

    case(
      &["Ex>"],
      &[launch((0, 0), &[(true, Direction::Right, (1, 0))])],
    );

    case(
      &[">^", "n^", "N."],
      &[
        launch((0, 0), &[(false, Direction::Up, (0, 1))]),
        launch(
          (0, 1),
          &[
            (false, Direction::Up, (0, 2)),
            (false, Direction::Right, (1, 1)),
          ],
        ),
        launch((0, 2), &[(false, Direction::Right, (1, 2))]),
        launch((1, 1), &[(false, Direction::Up, (1, 2))]),
        launch((1, 2), &[(false, Direction::Up, (1, 6))]),
      ],
    );
  }

  #[test]
  fn refill() {
    let mut rack = Rack::parse(&[">..", "Ex>"]);

    rack.refill(
      &[
        launch((0, 1), &[(false, Direction::Right, (0, 0))]),
        launch((0, 0), &[(true, Direction::Right, (1, 0))]),
      ],
      &mut Rng::new(1),
      2,
    );

    assert_eq!(
      [(0, 1), (0, 0), (1, 0), (2, 0)].map(|(column, row)| {
        rack
          .0
          .get(&I16Vec2::new(column, row))
          .map(|rocket| rocket.kind)
      }),
      [
        Some(Kind::Plain),
        Some(Kind::Starter),
        Some(Kind::Plain),
        Some(Kind::Plain),
      ],
    );
  }

  #[test]
  fn rotate() {
    let mut rack = Rack::parse(&["^xn."]);

    for column in 0..4 {
      rack.rotate(I16Vec2::new(column, 0));
    }

    assert_eq!(rack, Rack::parse(&[">xe."]));
  }
}
