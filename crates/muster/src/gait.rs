use super::*;

#[derive(Component, Debug, Default, PartialEq)]
#[require(Sprite)]
pub(crate) struct Gait {
  pub(crate) frames: [Handle<Image>; 2],
  pub(crate) left: bool,
  pub(crate) stride: f32,
}

impl Gait {
  const PACE: f32 = 5.0;

  const STILL: f32 = 0.01;

  const TURN: f32 = 0.05;

  pub(crate) fn advance(&mut self, travel: Vec2) {
    let distance = travel.length();

    self.stride = if distance > Self::STILL {
      (self.stride + distance).rem_euclid(Self::PACE * 2.0)
    } else {
      0.0
    };

    if travel.x.abs() > Self::TURN {
      self.left = travel.x < 0.0;
    }
  }

  pub(crate) fn pose(mut gaits: Query<(&Gait, &mut Sprite)>) {
    for (gait, mut sprite) in &mut gaits {
      let frame = &gait.frames[usize::from(gait.stride >= Self::PACE)];

      if sprite.image != *frame {
        sprite.image = frame.clone();
      }

      if sprite.flip_x != gait.left {
        sprite.flip_x = gait.left;
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn advance() {
    #[track_caller]
    fn case(stride: f32, travel: (f32, f32), expected: (bool, f32)) {
      let mut gait = Gait {
        left: true,
        stride,
        ..default()
      };

      gait.advance(Vec2::new(travel.0, travel.1));

      assert_eq!((gait.left, gait.stride), expected);
    }

    case(4.0, (0.0, 0.0), (true, 0.0));
    case(4.0, (0.0, 2.0), (true, 6.0));
    case(4.0, (2.0, 0.0), (false, 6.0));
    case(9.0, (-2.0, 0.0), (true, 1.0));
  }

  #[test]
  fn pose() {
    #[track_caller]
    fn case(stride: f32, left: bool, expected: (usize, bool)) {
      let mut world = World::new();

      let mut images = Assets::<Image>::default();

      let frames = [images.add(Image::default()), images.add(Image::default())];

      let gait = world
        .spawn(Gait {
          frames: frames.clone(),
          left,
          stride,
        })
        .id();

      world.run_system_once(Gait::pose).unwrap();

      let sprite = world.get::<Sprite>(gait).unwrap();

      assert_eq!(
        (&sprite.image, sprite.flip_x),
        (&frames[expected.0], expected.1)
      );
    }

    case(0.0, false, (0, false));
    case(5.0, true, (1, true));
  }
}
