use super::*;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) struct Paddle {
  pub(crate) lean: Lean,
  pub(crate) temper: Temper,
}

impl Paddle {
  pub(crate) fn all() -> impl Iterator<Item = Self> {
    Lean::ALL.into_iter().flat_map(|lean| {
      Temper::ALL
        .into_iter()
        .map(move |temper| Self { lean, temper })
    })
  }

  pub(crate) fn beam(lean: Lean, ink: Ink) -> Bitmap {
    let (light, dark) = ink.shades();

    let (from, to) = match lean {
      Lean::Left => (8, -9),
      Lean::Right => (-9, 8),
    };

    let mut bitmap = Bitmap::new(18, 12);

    for (sag, ink) in [(0, light), (1, ink), (2, dark)] {
      bitmap.line(I16Vec2::new(from, 5 - sag), I16Vec2::new(to, -3 - sag), ink);
    }

    bitmap
  }

  pub(crate) fn bitmap(self) -> Bitmap {
    let (beam, eye, pupil) = match self.temper {
      Temper::Alert => (Ink::Mist, Ink::Bone, (8, 5, 2, 2)),
      Temper::Dozing => (Ink::Violet, Ink::Dusk, (7, 6, 4, 1)),
      Temper::Stirring => (Ink::Violet, Ink::Gold, (8, 6, 2, 1)),
    };

    let (left, top, width, height) = pupil;

    let mut bitmap = Self::beam(self.lean, beam);
    bitmap.fill(7, 4, 4, 4, eye);
    bitmap.fill(left, top, width, height, Ink::Void);
    bitmap
  }

  pub(crate) fn pass(&mut self) -> (Lean, bool) {
    let lean = self.lean;

    let flips = self.temper != Temper::Dozing;

    self.temper = match self.temper {
      Temper::Alert => Temper::Alert,
      Temper::Dozing => Temper::Stirring,
      Temper::Stirring => Temper::Dozing,
    };

    if flips {
      self.lean = lean.flipped();
    }

    (lean, flips)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn bitmap() {
    assert_eq!(
      Paddle::all()
        .map(|paddle| paddle.bitmap().size())
        .collect::<Vec<Vec2>>(),
      [Vec2::new(18.0, 12.0); 6],
    );
  }

  #[test]
  fn pass() {
    #[track_caller]
    fn case(temper: Temper, expected: [(Lean, bool, Lean, Temper); 2]) {
      let mut paddle = Paddle {
        lean: Lean::Left,
        temper,
      };

      assert_eq!(
        [(); 2].map(|()| {
          let (lean, flips) = paddle.pass();
          (lean, flips, paddle.lean, paddle.temper)
        }),
        expected,
      );
    }

    case(
      Temper::Alert,
      [
        (Lean::Left, true, Lean::Right, Temper::Alert),
        (Lean::Right, true, Lean::Left, Temper::Alert),
      ],
    );

    case(
      Temper::Dozing,
      [
        (Lean::Left, false, Lean::Left, Temper::Stirring),
        (Lean::Left, true, Lean::Right, Temper::Dozing),
      ],
    );
  }
}
