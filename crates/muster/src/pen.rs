use super::*;

pub(crate) struct Pen;

impl Pen {
  const DEPTH: f32 = 14.0;

  const FAR: f32 = 142.0;

  pub(crate) const LEFT: f32 = 96.0;

  pub(crate) const MOUTH: Vec2 = Vec2::new(112.0, 0.0);

  const ROWS: [f32; 5] = [0.0, 14.0, -14.0, 28.0, -28.0];

  const SILL: f32 = 6.0;

  pub(crate) const TOP: f32 = 40.0;

  const WALLS: [(Vec2, Vec2); 4] = [
    (Vec2::new(95.0, 14.0), Vec2::new(97.0, 41.0)),
    (Vec2::new(95.0, -41.0), Vec2::new(97.0, -14.0)),
    (Vec2::new(95.0, 39.0), Vec2::new(170.0, 41.0)),
    (Vec2::new(95.0, -41.0), Vec2::new(170.0, -39.0)),
  ];

  pub(crate) fn confine(point: Vec2, radius: f32) -> Vec2 {
    Self::WALLS
      .into_iter()
      .fold(point, |point, (low, high)| {
        let nearest = point.clamp(low, high);

        let offset = point - nearest;

        if offset.length() < radius {
          nearest + offset.normalize_or(Vec2::NEG_X) * radius
        } else {
          point
        }
      })
      .clamp(-Meadow::EDGE, Meadow::EDGE)
  }

  pub(crate) fn holds(point: Vec2) -> bool {
    point.x > Self::LEFT + Self::SILL && point.y.abs() < Self::TOP
  }

  pub(crate) fn stall(index: u8) -> Vec2 {
    Vec2::new(
      Self::FAR - Self::DEPTH * f32::from(index / 5 % 3),
      Self::ROWS[usize::from(index % 5)],
    )
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn confine() {
    #[track_caller]
    fn case(point: (f32, f32), expected: (f32, f32)) {
      assert_eq!(
        Pen::confine(Vec2::new(point.0, point.1), 5.0),
        Vec2::new(expected.0, expected.1),
      );
    }

    case((0.0, 0.0), (0.0, 0.0));
    case((-200.0, 200.0), (-150.0, 90.0));
    case((93.0, 30.0), (90.0, 30.0));
    case((99.0, -30.0), (102.0, -30.0));
    case((96.0, 0.0), (96.0, 0.0));
    case((96.0, 30.0), (91.0, 30.0));
    case((120.0, 37.0), (120.0, 34.0));
    case((120.0, 43.0), (120.0, 46.0));
    case((120.0, -37.0), (120.0, -34.0));
    case((149.0, 0.0), (149.0, 0.0));
  }

  #[test]
  fn holds() {
    #[track_caller]
    fn case(point: (f32, f32), expected: bool) {
      assert_eq!(Pen::holds(Vec2::new(point.0, point.1)), expected);
    }

    case((102.0, 0.0), false);
    case((103.0, 0.0), true);
    case((120.0, 39.0), true);
    case((120.0, -41.0), false);
  }

  #[test]
  fn stall() {
    #[track_caller]
    fn case(index: u8, expected: (f32, f32)) {
      assert_eq!(Pen::stall(index), Vec2::new(expected.0, expected.1));
    }

    case(0, (142.0, 0.0));
    case(4, (142.0, -28.0));
    case(5, (128.0, 0.0));
    case(13, (114.0, 28.0));
    case(15, (142.0, 0.0));
  }
}
