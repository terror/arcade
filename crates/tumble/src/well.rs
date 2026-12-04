use super::*;

#[derive(Debug, Default, PartialEq, Resource)]
pub(crate) struct Well(pub(crate) HashMap<I16Vec2, Ink>);

impl Well {
  const FLASH: f32 = 0.15;

  const GROUP: usize = 4;

  pub(crate) fn draw(
    hand: Res<Hand>,
    skin: Res<Skin>,
    tiles: Query<Entity, With<Tile>>,
    well: Res<Well>,
    mut commands: Commands,
    mut status: ResMut<Status>,
  ) {
    status.set("tiles", well.0.len());

    status.set(
      "column",
      hand
        .piece
        .as_ref()
        .map_or(String::new(), |piece| piece.origin.x.to_string()),
    );

    status.set("shifts", hand.shifts);
    status.set("turns", hand.turns);

    for tile in &tiles {
      commands.entity(tile).despawn();
    }

    let foot = hand.piece.as_ref().and_then(Piece::foot);

    let partner = hand.piece.as_ref().and_then(|piece| well.partner(piece));

    let falling =
      hand.piece.iter().flat_map(Piece::cells).map(|(cell, ink)| {
        (
          Board::GRID.center(cell),
          ink,
          (foot == Some(cell)).then_some("trio"),
        )
      });

    let preview = hand.next.tiles.iter().map(|(offset, ink)| {
      (Board::PREVIEW + *offset * Board::GRID.size, *ink, None)
    });

    let settled = well.0.iter().map(|(cell, ink)| {
      (
        Board::GRID.center(*cell),
        *ink,
        (partner == Some(*cell)).then_some("match"),
      )
    });

    for (position, ink, spot) in falling.chain(preview).chain(settled) {
      let mut tile = commands.spawn((
        Tile,
        Sprite::from_image(skin.tile(ink)),
        Transform::from_translation(position.as_vec2().extend(2.0)),
      ));

      if let Some(spot) = spot {
        tile.insert(Spot(spot));
      }
    }
  }

  pub(crate) fn fits(&self, piece: &Piece) -> bool {
    piece.cells().all(|(cell, _)| {
      Board::GRID.contains(cell) && !self.0.contains_key(&cell)
    })
  }

  fn groups(&self) -> Vec<Vec<I16Vec2>> {
    let mut seen = HashSet::<I16Vec2>::new();

    let mut groups = Vec::new();

    for start in Board::GRID.cells() {
      let Some(ink) = self.0.get(&start) else {
        continue;
      };

      if !seen.insert(start) {
        continue;
      }

      let mut group = vec![start];

      let mut index = 0;

      while let Some(cell) = group.get(index).copied() {
        index += 1;

        for direction in Direction::ALL {
          let neighbor = cell + direction.vector();

          if self.0.get(&neighbor) == Some(ink) && seen.insert(neighbor) {
            group.push(neighbor);
          }
        }
      }

      if group.len() >= Self::GROUP {
        groups.push(group);
      }
    }

    groups
  }

  fn partner(&self, piece: &Piece) -> Option<I16Vec2> {
    (0..Board::GRID.columns)
      .filter_map(|column| {
        (0..Board::GRID.rows)
          .rev()
          .map(|row| I16Vec2::new(column, row))
          .find(|cell| self.0.contains_key(cell))
      })
      .filter(|cell| {
        piece
          .tiles
          .iter()
          .any(|(_, ink)| self.0.get(cell) == Some(ink))
      })
      .min_by_key(|cell| (cell.x - piece.origin.x).abs())
  }

  pub(crate) fn resolve(
    time: Res<Time>,
    mut clock: ResMut<Clock>,
    mut commands: Commands,
    mut hand: ResMut<Hand>,
    mut rng: ResMut<Rng>,
    mut round: ResMut<Round>,
    mut well: ResMut<Well>,
  ) {
    if hand.piece.is_some() || !clock.settle.tick(time.delta()).is_finished() {
      return;
    }

    well.settle();

    let groups = well.groups();

    if groups.is_empty() {
      let next = Piece::deal(&mut rng, round.level());
      hand.piece = Some(mem::replace(&mut hand.next, next));
      round.chain = 0;
      clock.fall = Timer::new(round.period(), TimerMode::Repeating);
      return;
    }

    round.chain += 1;

    commands.spawn(Sound::Pop);

    if round.chain > 1 {
      commands.spawn(Sound::Coin);
    }

    for cell in groups.iter().flatten() {
      well.0.remove(cell);
      round.score += Round::POINTS * round.chain;

      commands.spawn((
        Lifetime::new(Self::FLASH),
        Sprite::from_color(Ink::Bone, Vec2::splat(Board::GRID.size.into())),
        Transform::from_translation(
          Board::GRID.center(*cell).as_vec2().extend(3.0),
        ),
      ));
    }

    let level = round.level();

    round.cleared += 1;

    if round.level() > level {
      commands.spawn(Sound::Fanfare);
    }

    clock.settle = Clock::once(Clock::POP);
  }

  fn settle(&mut self) {
    for column in 0..Board::GRID.columns {
      let inks = (0..Board::GRID.rows)
        .filter_map(|row| self.0.remove(&I16Vec2::new(column, row)))
        .collect::<Vec<Ink>>();

      for (row, ink) in (0..).zip(inks) {
        self.0.insert(I16Vec2::new(column, row), ink);
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  fn well(rows: &[&str]) -> Well {
    Well(
      rows
        .iter()
        .rev()
        .zip(0..)
        .flat_map(|(line, row)| {
          line
            .chars()
            .zip(0..)
            .filter_map(move |(character, column)| {
              let ink = match character {
                'a' => Ink::Aqua,
                'c' => Ink::Cherry,
                'g' => Ink::Gold,
                _ => return None,
              };

              Some((I16Vec2::new(column, row), ink))
            })
        })
        .collect(),
    )
  }

  fn world(start: Well, piece: Option<Piece>, elapsed: u64) -> World {
    let mut world = World::new();

    let mut time = Time::<()>::default();
    time.advance_by(Duration::from_millis(elapsed));

    world.insert_resource(Hand {
      next: Piece::mono(Ink::Gold),
      piece,
      shifts: 1,
      turns: 2,
    });

    world.insert_resource(Rng::new(1));
    world.insert_resource(start);
    world.insert_resource(time);
    world.init_resource::<Clock>();
    world.init_resource::<Round>();
    world.init_resource::<Skin>();
    world.init_resource::<Status>();

    world
  }

  #[test]
  fn draw() {
    let mut world = world(well(&["a"]), Some(Piece::mono(Ink::Aqua)), 0);

    world.spawn(Tile);

    world.run_system_once(Well::draw).unwrap();

    let status = world.resource::<Status>();

    assert_eq!(
      ["tiles", "column", "shifts", "turns"].map(|key| status.get(key)),
      [Some("1"), Some("3"), Some("1"), Some("2")],
    );

    let mut spots = world
      .query_filtered::<(&Spot, &Transform), With<Tile>>()
      .iter(&world)
      .map(|(spot, transform)| (spot.0, transform.translation.xy()))
      .collect::<Vec<(&str, Vec2)>>();

    spots.sort_by(|a, b| a.0.cmp(b.0));

    assert_eq!(
      spots,
      [
        ("match", Vec2::new(-42.0, -90.0)),
        ("trio", Vec2::new(-6.0, 66.0)),
      ],
    );

    let mut tiles = world
      .query_filtered::<&Transform, With<Tile>>()
      .iter(&world)
      .map(|transform| (transform.translation.x, transform.translation.y))
      .collect::<Vec<(f32, f32)>>();

    tiles.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));

    assert_eq!(
      tiles,
      [
        (-42.0, -90.0),
        (-6.0, 66.0),
        (-6.0, 78.0),
        (-6.0, 90.0),
        (104.0, 28.0),
        (104.0, 40.0),
        (104.0, 52.0),
      ],
    );
  }

  #[test]
  fn fits() {
    #[track_caller]
    fn case(piece: &Piece, expected: bool) {
      assert_eq!(well(&["...c"]).fits(piece), expected);
    }

    let piece = Piece::mono(Ink::Aqua);

    case(&piece, true);
    case(&piece.shifted(I16Vec2::new(0, 1)), false);
    case(&piece.shifted(I16Vec2::new(-4, 0)), false);
    case(&piece.shifted(I16Vec2::new(0, -12)), true);
    case(&piece.shifted(I16Vec2::new(0, -13)), false);
  }

  #[test]
  fn groups() {
    #[track_caller]
    fn case(rows: &[&str], expected: &[usize]) {
      assert_eq!(
        well(rows)
          .groups()
          .iter()
          .map(Vec::len)
          .collect::<Vec<usize>>(),
        expected,
      );
    }

    case(&["ccc", "aga"], &[]);
    case(&["cc", "cc"], &[4]);
    case(&["c.aaaa", "cccg.."], &[4, 4]);
    case(&["cgcc", "ccgc"], &[]);
  }

  #[test]
  fn partner() {
    #[track_caller]
    fn case(rows: &[&str], expected: Option<(i16, i16)>) {
      assert_eq!(
        well(rows).partner(&Piece::mono(Ink::Aqua)),
        expected.map(|(column, row)| I16Vec2::new(column, row)),
      );
    }

    case(&["c..g"], None);
    case(&["c", "a"], None);
    case(&["a....", "ac..a"], Some((4, 0)));
    case(&["a.....a"], Some((0, 0)));
  }

  #[test]
  fn resolve_clears_groups() {
    #[track_caller]
    fn case(round: Round, expected: (Round, Vec<Sound>)) {
      let mut world = world(well(&["a", ".", "cccc"]), None, 200);

      world.insert_resource(round);

      world.run_system_once(Well::resolve).unwrap();

      let flashes = world.query::<&Lifetime>().iter(&world).count();

      let mut sounds = world
        .query::<&Sound>()
        .iter(&world)
        .copied()
        .collect::<Vec<Sound>>();

      sounds.sort();

      assert_eq!(
        (
          world.resource::<Well>(),
          (*world.resource::<Round>(), sounds),
          world.resource::<Hand>().piece.is_none(),
          flashes,
          world.resource::<Clock>().settle.duration(),
        ),
        (
          &well(&["a", "."]),
          expected,
          true,
          4,
          Duration::from_secs_f32(0.3),
        ),
      );
    }

    case(
      Round::default(),
      (
        Round {
          chain: 1,
          cleared: 1,
          score: 40,
        },
        vec![Sound::Pop],
      ),
    );

    case(
      Round {
        chain: 1,
        cleared: 4,
        score: 0,
      },
      (
        Round {
          chain: 2,
          cleared: 5,
          score: 80,
        },
        vec![Sound::Coin, Sound::Fanfare, Sound::Pop],
      ),
    );
  }

  #[test]
  fn resolve_deals_next_piece() {
    #[track_caller]
    fn case(piece: Option<Piece>, elapsed: u64, expected: Option<Piece>) {
      let mut world = world(well(&["a", "."]), piece, elapsed);

      world.insert_resource(Round {
        chain: 2,
        ..default()
      });

      world.run_system_once(Well::resolve).unwrap();

      let dealt = expected.is_some();

      assert_eq!(
        (
          world.resource::<Hand>().piece.clone(),
          world.resource::<Round>().chain,
          world.resource::<Well>() == &well(&["a"]),
        ),
        (expected, if dealt { 0 } else { 2 }, dealt),
      );
    }

    case(None, 100, None);
    case(None, 200, Some(Piece::mono(Ink::Gold)));
  }

  #[test]
  fn settle() {
    let mut actual = well(&["a.c", "...", "g.a", "c.."]);
    actual.settle();
    assert_eq!(actual, well(&["a..", "g.c", "c.a"]));
  }
}
