use super::*;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) enum Shape {
  Circle,
  Square,
  Star,
  Triangle,
}

impl Shape {
  pub(crate) const ALL: [Self; 4] =
    [Self::Circle, Self::Square, Self::Star, Self::Triangle];

  pub(crate) fn icon(self, ink: Ink) -> Result<Bitmap> {
    let art = Bitmap::parse(match self {
      Self::Circle => {
        "
        ...5555...
        .55555555.
        .55555555.
        5555555555
        5555555555
        5555555555
        5555555555
        .55555555.
        .55555555.
        ...5555...
        "
      }
      Self::Square => {
        "
        ..........
        .55555555.
        .55555555.
        .55555555.
        .55555555.
        .55555555.
        .55555555.
        .55555555.
        .55555555.
        ..........
        "
      }
      Self::Star => {
        "
        ....55....
        ....55....
        ...5555...
        5555555555
        .55555555.
        ..555555..
        ..555555..
        .55555555.
        .555..555.
        55......55
        "
      }
      Self::Triangle => {
        "
        ....55....
        ....55....
        ...5555...
        ...5555...
        ..555555..
        ..555555..
        .55555555.
        .55555555.
        5555555555
        5555555555
        "
      }
    })?;

    let mut icon = Bitmap::new(art.width(), art.height());

    for (x, y, _) in art.pixels() {
      icon.fill(x, y, 1, 1, ink);
    }

    Ok(icon)
  }

  pub(crate) fn ink(self) -> Ink {
    match self {
      Self::Circle => Ink::Aqua,
      Self::Square => Ink::Gold,
      Self::Star => Ink::Orchid,
      Self::Triangle => Ink::Lime,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn icon() {
    #[track_caller]
    fn case(shape: Shape, expected: usize) {
      let icon = shape.icon(Ink::Wine).unwrap();

      assert_eq!(
        (
          icon.size(),
          icon
            .pixels()
            .filter(|(_, _, ink)| *ink == Ink::Wine)
            .count(),
        ),
        (Vec2::splat(10.0), expected),
      );
    }

    case(Shape::Circle, 80);
    case(Shape::Square, 64);
    case(Shape::Star, 56);
    case(Shape::Triangle, 60);
  }
}
