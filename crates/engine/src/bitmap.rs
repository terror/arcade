use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Bitmap {
  height: u16,
  pixels: Vec<Option<Ink>>,
  width: u16,
}

impl Bitmap {
  fn band(
    &mut self,
    center: I16Vec2,
    inner: Option<i16>,
    outer: i16,
    ink: Ink,
  ) {
    let rim = |radius: i16| {
      let radius = i32::from(radius);
      radius * (2 * radius + 1)
    };

    for y in -outer..=outer {
      for x in -outer..=outer {
        let distance = 2 * (i32::from(x).pow(2) + i32::from(y).pow(2));

        if distance <= rim(outer)
          && inner.is_none_or(|inner| distance > rim(inner))
        {
          self.plot(center + I16Vec2::new(x, y), ink);
        }
      }
    }
  }

  pub fn disc(&mut self, center: I16Vec2, radius: i16, ink: Ink) {
    self.band(center, None, radius, ink);
  }

  pub fn fill(
    &mut self,
    left: u16,
    top: u16,
    width: u16,
    height: u16,
    ink: Ink,
  ) {
    for y in top..top.saturating_add(height).min(self.height) {
      for x in left..left.saturating_add(width).min(self.width) {
        let index = self.index(x, y);
        self.pixels[index] = Some(ink);
      }
    }
  }

  #[must_use]
  pub fn height(&self) -> u16 {
    self.height
  }

  #[must_use]
  pub fn image(&self) -> Image {
    Image::new(
      Extent3d {
        depth_or_array_layers: 1,
        height: self.height.into(),
        width: self.width.into(),
      },
      TextureDimension::D2,
      self.rgba(),
      TextureFormat::Rgba8UnormSrgb,
      RenderAssetUsages::default(),
    )
  }

  fn index(&self, x: u16, y: u16) -> usize {
    usize::from(y) * usize::from(self.width) + usize::from(x)
  }

  pub fn line(&mut self, from: I16Vec2, to: I16Vec2, ink: Ink) {
    let (from, to) = (from.as_ivec2(), to.as_ivec2());

    let delta = (to - from).abs();

    let step = (to - from).signum();

    let mut error = delta.x - delta.y;

    let mut point = from;

    loop {
      self.plot(point.as_i16vec2(), ink);

      if point == to {
        break;
      }

      let doubled = error * 2;

      if doubled > -delta.y {
        error -= delta.y;
        point.x += step.x;
      }

      if doubled < delta.x {
        error += delta.x;
        point.y += step.y;
      }
    }
  }

  #[must_use]
  pub fn new(width: u16, height: u16) -> Self {
    Self {
      height,
      pixels: vec![None; usize::from(width) * usize::from(height)],
      width,
    }
  }

  pub fn parse(text: &str) -> Result<Self> {
    let rows = text
      .lines()
      .map(str::trim)
      .filter(|row| !row.is_empty())
      .collect::<Vec<&str>>();

    let expected = rows
      .first()
      .ok_or_else(|| error::Empty.build())?
      .chars()
      .count();

    let mut pixels = Vec::new();

    for (row, line) in rows.iter().enumerate() {
      let actual = line.chars().count();

      ensure!(
        actual == expected,
        error::Ragged {
          actual,
          expected,
          row
        }
      );

      for (column, character) in line.chars().enumerate() {
        pixels.push(match character {
          '.' => None,
          _ => Some(Ink::from_symbol(character).ok_or_else(|| {
            error::UnknownInk {
              character,
              column,
              row,
            }
            .build()
          })?),
        });
      }
    }

    Ok(Self {
      height: u16::try_from(rows.len()).map_err(|_| error::Size.build())?,
      pixels,
      width: u16::try_from(expected).map_err(|_| error::Size.build())?,
    })
  }

  pub fn pixels(&self) -> impl Iterator<Item = (u16, u16, Ink)> + '_ {
    (0..self.height).flat_map(move |y| {
      (0..self.width).filter_map(move |x| {
        self.pixels[self.index(x, y)].map(|ink| (x, y, ink))
      })
    })
  }

  pub fn plot(&mut self, point: I16Vec2, ink: Ink) {
    let (Ok(x), Ok(y)) = (
      u16::try_from(i32::from(self.width / 2) + i32::from(point.x)),
      u16::try_from(i32::from(self.height / 2) - i32::from(point.y)),
    ) else {
      return;
    };

    if x < self.width && y < self.height {
      let index = self.index(x, y);
      self.pixels[index] = Some(ink);
    }
  }

  #[must_use]
  pub fn rgba(&self) -> Vec<u8> {
    self
      .pixels
      .iter()
      .flat_map(|pixel| match pixel {
        Some(ink) => {
          let [red, green, blue] = ink.rgb();
          [red, green, blue, u8::MAX]
        }
        None => [0; 4],
      })
      .collect()
  }

  pub fn ring(&mut self, center: I16Vec2, radius: i16, ink: Ink) {
    self.band(
      center,
      radius.checked_sub(1).filter(|inner| *inner >= 0),
      radius,
      ink,
    );
  }

  #[must_use]
  pub fn scale(&self, factor: u16) -> Self {
    let mut scaled = Self::new(self.width * factor, self.height * factor);

    for y in 0..scaled.height {
      for x in 0..scaled.width {
        let index = scaled.index(x, y);
        scaled.pixels[index] = self.pixels[self.index(x / factor, y / factor)];
      }
    }

    scaled
  }

  #[must_use]
  pub fn size(&self) -> Vec2 {
    Vec2::new(self.width.into(), self.height.into())
  }

  pub fn sprite(&self, images: &mut Assets<Image>) -> Sprite {
    Sprite::from_image(images.add(self.image()))
  }

  pub fn stamp(&mut self, other: &Self, x: i16, y: i16) {
    let left =
      i32::from(self.width / 2) + i32::from(x) - i32::from(other.width / 2);

    let top =
      i32::from(self.height / 2) - i32::from(y) - i32::from(other.height / 2);

    for row in 0..other.height {
      for column in 0..other.width {
        let Some(ink) = other.pixels[other.index(column, row)] else {
          continue;
        };

        let (Ok(x), Ok(y)) = (
          u16::try_from(left + i32::from(column)),
          u16::try_from(top + i32::from(row)),
        ) else {
          continue;
        };

        if x < self.width && y < self.height {
          let index = self.index(x, y);
          self.pixels[index] = Some(ink);
        }
      }
    }
  }

  pub fn text(text: &str, ink: Ink) -> Result<Self> {
    let glyphs = text
      .chars()
      .map(|character| {
        Font::glyph(character).ok_or_else(|| error::Glyph { character }.build())
      })
      .collect::<Result<Vec<[u8; 7]>>>()?;

    ensure!(!glyphs.is_empty(), error::Empty);

    let width = u16::try_from(glyphs.len())
      .ok()
      .and_then(|count| count.checked_mul(Font::ADVANCE))
      .ok_or_else(|| error::Size.build())?
      - 1;

    let mut bitmap = Self::new(width, Font::HEIGHT);

    for (left, glyph) in (0..).step_by(Font::ADVANCE.into()).zip(glyphs) {
      for (top, row) in (0..).zip(glyph) {
        for column in 0..Font::WIDTH {
          if row & (1 << (Font::WIDTH - 1 - column)) != 0 {
            bitmap.fill(left + column, top, 1, 1, ink);
          }
        }
      }
    }

    Ok(bitmap)
  }

  #[must_use]
  pub fn width(&self) -> u16 {
    self.width
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn fill_clips() {
    let mut bitmap = Bitmap::new(2, 2);
    bitmap.fill(1, 1, 5, 5, Ink::Bone);
    assert_eq!(bitmap, Bitmap::parse("..\n.5").unwrap());
  }

  #[test]
  fn parse_errors() {
    #[track_caller]
    fn case(text: &str, expected: &str) {
      assert_eq!(Bitmap::parse(text).unwrap_err().to_string(), expected);
    }

    case("", "bitmap is empty");
    case("05\n0", "row 1 has width 1 but expected 2");
    case("0g", "unknown ink `g` at row 0 column 1");
  }

  #[test]
  fn pixels() {
    assert_eq!(
      Bitmap::parse(".5\n6.")
        .unwrap()
        .pixels()
        .collect::<Vec<(u16, u16, Ink)>>(),
      [(1, 0, Ink::Bone), (0, 1, Ink::Cherry)],
    );
  }

  #[test]
  fn rgba() {
    assert_eq!(
      Bitmap::parse(".5").unwrap().rgba(),
      [0, 0, 0, 0, 0xf2, 0xef, 0xe2, 0xff],
    );
  }

  #[test]
  fn scale() {
    assert_eq!(
      Bitmap::parse(".5").unwrap().scale(2),
      Bitmap::parse("..55\n..55").unwrap(),
    );
  }

  #[test]
  fn stamp() {
    #[track_caller]
    fn case(x: i16, y: i16, expected: &str) {
      let mut bitmap = Bitmap::new(4, 4);
      bitmap.stamp(&Bitmap::parse("55\n55").unwrap(), x, y);
      assert_eq!(bitmap, Bitmap::parse(expected).unwrap());
    }

    case(0, 0, "....\n.55.\n.55.\n....");
    case(1, 1, "..55\n..55\n....\n....");
    case(-2, -2, "....\n....\n....\n5...");
    case(9, 9, "....\n....\n....\n....");
  }

  #[test]
  fn text() {
    assert_eq!(
      Bitmap::text("i!", Ink::Bone).unwrap(),
      Bitmap::parse(
        "
        .555....5..
        ..5.....5..
        ..5.....5..
        ..5.....5..
        ..5.....5..
        ..5........
        .555....5..
        "
      )
      .unwrap(),
    );
  }

  #[test]
  fn text_errors() {
    #[track_caller]
    fn case(text: &str, expected: &str) {
      assert_eq!(
        Bitmap::text(text, Ink::Bone).unwrap_err().to_string(),
        expected,
      );
    }

    case("", "bitmap is empty");
    case("~", "no glyph for character `~`");
  }

  #[test]
  fn draw() {
    #[track_caller]
    fn case(draw: fn(&mut Bitmap), expected: &str) {
      let mut bitmap = Bitmap::new(5, 5);
      draw(&mut bitmap);
      assert_eq!(bitmap, Bitmap::parse(expected).unwrap());
    }

    case(
      |bitmap| bitmap.disc(I16Vec2::ZERO, 2, Ink::Bone),
      "
        .555.
        55555
        55555
        55555
        .555.
      ",
    );

    case(
      |bitmap| {
        bitmap.line(I16Vec2::new(-2, -2), I16Vec2::new(2, 2), Ink::Bone);
      },
      "
        ....5
        ...5.
        ..5..
        .5...
        5....
      ",
    );

    case(
      |bitmap| {
        bitmap.plot(I16Vec2::new(-2, 2), Ink::Bone);
        bitmap.plot(I16Vec2::new(9, 9), Ink::Bone);
      },
      "
        5....
        .....
        .....
        .....
        .....
      ",
    );

    case(
      |bitmap| bitmap.ring(I16Vec2::ZERO, 2, Ink::Bone),
      "
        .555.
        55.55
        5...5
        55.55
        .555.
      ",
    );
  }
}
