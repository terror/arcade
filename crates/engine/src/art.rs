use super::*;

pub struct Art;

impl Art {
  #[must_use]
  pub fn arena() -> Bitmap {
    let mut bitmap = Self::frame();

    for (wall, trim) in [(0, 3), (317, 316)] {
      bitmap.fill(wall, 16, 3, 208, Ink::Slate);
      bitmap.fill(trim, 19, 1, 202, Ink::Mist);
    }

    bitmap
  }

  pub fn ball() -> Result<Bitmap> {
    Bitmap::parse(
      "
      .8888.
      858888
      888888
      888887
      888877
      .8877.
      ",
    )
  }

  #[must_use]
  pub fn bar(width: u16, height: u16, ink: Ink) -> Bitmap {
    let (light, dark) = ink.shades();

    let mut bitmap = Bitmap::new(width, height);

    bitmap.fill(1, 0, width.saturating_sub(2), height, ink);
    bitmap.fill(0, 1, width, height.saturating_sub(2), ink);

    if height > width {
      bitmap.fill(1, 2, 1, height.saturating_sub(6), light);
    } else {
      bitmap.fill(2, 1, width.saturating_sub(6), 1, light);
    }

    bitmap.fill(
      width.saturating_sub(1),
      1,
      1,
      height.saturating_sub(2),
      dark,
    );
    bitmap.fill(
      1,
      height.saturating_sub(1),
      width.saturating_sub(2),
      1,
      dark,
    );

    bitmap
  }

  #[must_use]
  pub fn brick(width: u16, height: u16, ink: Ink) -> Bitmap {
    let (light, dark) = ink.shades();

    let mut bitmap = Bitmap::new(width, height);

    bitmap.fill(0, 0, width, height, dark);
    bitmap.fill(
      0,
      0,
      width.saturating_sub(1),
      height.saturating_sub(1),
      light,
    );
    bitmap.fill(1, 1, width.saturating_sub(2), height.saturating_sub(2), ink);

    bitmap
  }

  #[must_use]
  pub fn frame() -> Bitmap {
    let mut bitmap = Bitmap::new(Screen::WIDTH, Screen::HEIGHT);
    bitmap.fill(0, 0, Screen::WIDTH, Screen::HEIGHT, Ink::Void);
    bitmap.fill(0, 16, Screen::WIDTH, 208, Ink::Slate);
    bitmap.fill(0, 19, Screen::WIDTH, 202, Ink::Mist);
    bitmap.fill(0, 20, Screen::WIDTH, 200, Ink::Night);
    bitmap
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn bar() {
    #[track_caller]
    fn case(width: u16, height: u16, expected: &str) {
      assert_eq!(
        Art::bar(width, height, Ink::Cherry),
        Bitmap::parse(expected).unwrap(),
      );
    }

    case(
      8,
      4,
      "
      .666666.
      66ee666f
      6666666f
      .ffffff.
      ",
    );

    case(
      4,
      8,
      "
      .66.
      666f
      6e6f
      6e6f
      666f
      666f
      666f
      .ff.
      ",
    );
  }

  #[test]
  fn brick() {
    assert_eq!(
      Art::brick(5, 4, Ink::Cherry),
      Bitmap::parse(
        "
        eeeef
        e666f
        e666f
        fffff
        "
      )
      .unwrap(),
    );
  }
}
