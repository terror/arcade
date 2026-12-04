use super::*;

#[derive(Debug, PartialEq, Resource)]
pub(crate) struct Lattice {
  pub(crate) paddles: HashMap<I16Vec2, Paddle>,
  pub(crate) rows: i16,
}

impl Lattice {
  const LANES: i16 = 10;

  pub(crate) const ROWS: i16 = 5;

  pub(crate) fn draw(
    lattice: Res<Lattice>,
    skin: Res<Skin>,
    mut slots: Query<(&Slot, &mut Sprite, &mut Visibility)>,
  ) {
    for (slot, mut sprite, mut visibility) in &mut slots {
      sprite.image = lattice.paddles.get(&slot.0).map_or_else(
        || skin.bumper(Self::guard(slot.0.x)),
        |paddle| skin.paddle(*paddle),
      );

      visibility.set_if_neq(if slot.0.y < lattice.rows {
        Visibility::Inherited
      } else {
        Visibility::Hidden
      });
    }
  }

  pub(crate) fn edge(cell: I16Vec2) -> bool {
    cell.x == 0 || cell.x == Self::LANES
  }

  pub(crate) fn escalate(
    balls: Query<(), With<Ball>>,
    round: Res<Round>,
    mut lattice: ResMut<Lattice>,
    mut rng: ResMut<Rng>,
  ) {
    if !balls.is_empty() {
      return;
    }

    let rows = round.rows();

    if lattice.rows != rows {
      lattice.rows = rows;
    }

    let alert = Self::slots()
      .filter(|cell| {
        lattice
          .paddles
          .get(cell)
          .is_some_and(|paddle| paddle.temper == Temper::Alert)
      })
      .collect::<Vec<I16Vec2>>();

    if lattice.paddles.len() - alert.len() >= round.sleepers() {
      return;
    }

    if let Some(paddle) = rng
      .pick(&alert)
      .and_then(|cell| lattice.paddles.get_mut(&cell))
    {
      paddle.temper = Temper::Dozing;
    }
  }

  pub(crate) fn guard(lane: i16) -> Lean {
    if lane == 0 { Lean::Right } else { Lean::Left }
  }

  pub(crate) fn pass(&mut self, cell: I16Vec2) -> (Lean, bool) {
    self
      .paddles
      .get_mut(&cell)
      .map_or((Self::guard(cell.x), false), Paddle::pass)
  }

  pub(crate) fn route(&self, chute: i16) -> Cup {
    let lane = (0..self.rows).fold(chute * 2 + 1, |lane, row| {
      lane
        + self
          .paddles
          .get(&I16Vec2::new(lane, row))
          .map_or(Self::guard(lane), |paddle| paddle.lean)
          .shift()
    });

    Cup(u8::try_from(lane / 2).unwrap_or_default())
  }

  pub(crate) fn slots() -> impl Iterator<Item = I16Vec2> {
    (0..Self::ROWS).flat_map(|row| {
      (1 - row % 2..=Self::LANES)
        .step_by(2)
        .map(move |lane| I16Vec2::new(lane, row))
    })
  }
}

impl Default for Lattice {
  fn default() -> Self {
    Self {
      paddles: Self::slots()
        .filter(|cell| !Self::edge(*cell))
        .map(|cell| {
          let lean = if cell.y % 2 == 0 {
            Lean::Left
          } else {
            Lean::Right
          };

          (
            cell,
            Paddle {
              lean,
              temper: Temper::Alert,
            },
          )
        })
        .collect(),
      rows: Round::default().rows(),
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn draw() {
    let mut world = World::new();

    let skin = Skin::new(&mut Assets::<Image>::default()).unwrap();

    let expected = [
      (
        skin.paddle(Paddle {
          lean: Lean::Left,
          temper: Temper::Alert,
        }),
        Visibility::Inherited,
      ),
      (skin.bumper(Lean::Right), Visibility::Inherited),
      (skin.bumper(Lean::Left), Visibility::Hidden),
    ];

    world.insert_resource(skin);
    world.init_resource::<Lattice>();

    let slots = [(1, 0), (0, 1), (10, 3)].map(|(lane, row)| {
      world
        .spawn((Slot(I16Vec2::new(lane, row)), Sprite::default()))
        .id()
    });

    world.run_system_once(Lattice::draw).unwrap();

    assert_eq!(
      slots.map(|slot| {
        (
          world.get::<Sprite>(slot).unwrap().image.clone(),
          *world.get::<Visibility>(slot).unwrap(),
        )
      }),
      expected,
    );
  }

  #[test]
  fn escalate() {
    #[track_caller]
    fn case(drops: u32, flying: bool, expected: (i16, usize)) {
      let mut world = World::new();

      world.insert_resource(Rng::new(1));
      world.insert_resource(Round { drops, ..default() });
      world.init_resource::<Lattice>();

      if flying {
        world.spawn(Ball {
          cell: I16Vec2::ZERO,
          ink: Ink::Gold,
        });
      }

      world.run_system_once(Lattice::escalate).unwrap();

      let lattice = world.resource::<Lattice>();

      assert_eq!(
        (
          lattice.rows,
          lattice
            .paddles
            .values()
            .filter(|paddle| paddle.temper == Temper::Dozing)
            .count(),
        ),
        expected,
      );
    }

    case(0, false, (3, 0));
    case(10, false, (5, 0));
    case(15, false, (5, 1));
    case(15, true, (3, 0));
  }

  #[test]
  fn layout() {
    let lattice = Lattice::default();

    let leans = |row: i16| {
      lattice
        .paddles
        .iter()
        .filter(|(cell, _)| cell.y == row)
        .map(|(_, paddle)| paddle.lean)
        .collect::<Vec<Lean>>()
    };

    assert_eq!(
      (
        Lattice::slots().count(),
        lattice.paddles.len(),
        lattice.rows,
        leans(0),
        leans(1),
      ),
      (27, 23, 3, vec![Lean::Left; 5], vec![Lean::Right; 4]),
    );
  }

  #[test]
  fn pass() {
    #[track_caller]
    fn case(cell: (i16, i16), expected: [(Lean, bool); 2]) {
      let mut lattice = Lattice::default();

      assert_eq!(
        [(); 2].map(|()| lattice.pass(I16Vec2::new(cell.0, cell.1))),
        expected,
      );
    }

    case((5, 0), [(Lean::Left, true), (Lean::Right, true)]);
    case((4, 1), [(Lean::Right, true), (Lean::Left, true)]);
    case((0, 1), [(Lean::Right, false); 2]);
    case((10, 3), [(Lean::Left, false); 2]);
  }
}
