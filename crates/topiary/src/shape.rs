use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Shape {
  Duck,
  Giraffe,
  Mushroom,
  Rabbit,
  Square,
  Teapot,
}

impl Shape {
  const ORDER: [Self; 6] = [
    Self::Square,
    Self::Mushroom,
    Self::Teapot,
    Self::Duck,
    Self::Rabbit,
    Self::Giraffe,
  ];

  fn art(self) -> &'static str {
    match self {
      Self::Duck => {
        "
        .............####...
        ............######..
        ............########
        ............######..
        .............####...
        #...........####....
        ##.........#####....
        ###......#########..
        ##################..
        ##################..
        .################...
        ..##############....
        ...############.....
        .....########.......
        "
      }
      Self::Giraffe => {
        "
        ..........##..
        ..........####
        .........#####
        .........##...
        .........##...
        .........##...
        .........##...
        ........###...
        ..###########.
        .############.
        #############.
        #.###########.
        #.##.....##...
        ..##.....##...
        ..##.....##...
        ..##.....##...
        ..##.....##...
        "
      }
      Self::Mushroom => {
        "
        .....######.....
        ...##########...
        ..############..
        .##############.
        ################
        ################
        ################
        .##############.
        .....######.....
        .....######.....
        .....######.....
        .....######.....
        ....########....
        ....########....
        "
      }
      Self::Rabbit => {
        "
        .......##.##..
        .......##.##..
        .......##.##..
        .......##.##..
        .......######.
        .......#######
        .......#######
        ...##########.
        ..##########..
        .###########..
        ############..
        ############..
        .###########..
        ..###########.
        ..############
        "
      }
      Self::Square => {
        "
        ############
        ############
        ############
        ############
        ############
        ############
        ############
        ############
        ############
        ############
        "
      }
      Self::Teapot => {
        "
        ...........##...........
        ..........####..........
        .......##########.......
        ......############......
        ##...##############.....
        ###..###################
        .###.##############...##
        ..#################...##
        ...################...##
        .....###################
        .....##############.....
        ......############......
        .......##########.......
        ......############......
        "
      }
    }
  }

  pub(crate) fn cells(self) -> HashSet<I16Vec2> {
    let rows = self
      .art()
      .lines()
      .map(str::trim)
      .filter(|row| !row.is_empty())
      .collect::<Vec<&str>>();

    let size = I16Vec2::new(
      rows
        .first()
        .map_or(0, |row| i16::try_from(row.len()).unwrap_or_default()),
      i16::try_from(rows.len()).unwrap_or_default(),
    );

    let origin = I16Vec2::new(
      (Garden::GRID.columns - size.x) / 2,
      i16::midpoint(Garden::GRID.rows, size.y) - 1,
    );

    (0..)
      .zip(rows)
      .flat_map(|(y, row)| {
        (0..)
          .zip(row.chars())
          .filter(|(_, character)| *character == '#')
          .map(move |(x, _)| origin + I16Vec2::new(x, -y))
      })
      .collect()
  }

  pub(crate) fn commission(number: u8, rng: &mut Rng) -> Self {
    Self::ORDER
      .get(usize::from(number.saturating_sub(1)))
      .copied()
      .or_else(|| rng.pick(&Self::ORDER[1..]))
      .unwrap_or(Self::Square)
  }

  pub(crate) fn name(self) -> String {
    format!("{self:?}").to_uppercase()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn cells() {
    #[track_caller]
    fn case(shape: Shape, expected: (usize, [i16; 4])) {
      let cells = shape.cells();

      let low = cells.iter().copied().reduce(I16Vec2::min).unwrap();

      let high = cells.iter().copied().reduce(I16Vec2::max).unwrap();

      assert_eq!((cells.len(), [low.x, low.y, high.x, high.y]), expected);
    }

    case(Shape::Duck, (138, [10, 5, 29, 18]));
    case(Shape::Giraffe, (91, [13, 3, 26, 19]));
    case(Shape::Mushroom, (144, [12, 5, 27, 18]));
    case(Shape::Rabbit, (125, [13, 4, 26, 18]));
    case(Shape::Square, (120, [14, 7, 25, 16]));
    case(Shape::Teapot, (189, [8, 5, 31, 18]));
  }

  #[test]
  fn commission() {
    let mut rng = Rng::new(1);

    assert_eq!(
      [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10]
        .map(|number| Shape::commission(number, &mut rng).name()),
      [
        "SQUARE", "SQUARE", "MUSHROOM", "TEAPOT", "DUCK", "RABBIT", "GIRAFFE",
        "GIRAFFE", "GIRAFFE", "TEAPOT", "MUSHROOM",
      ],
    );
  }
}
