use super::*;

pub struct Burst;

impl Burst {
  const DRAG: f32 = 2.0;

  const GRAVITY: f32 = 120.0;

  const LIFETIME: f32 = 0.45;

  const SPEED: f32 = 70.0;

  pub fn spawn(commands: &mut Commands, origin: Vec2, ink: Ink, count: u8) {
    for index in 0..count {
      let angle = TAU * f32::from(index) / f32::from(count);

      let speed = if index % 2 == 0 {
        Self::SPEED
      } else {
        Self::SPEED * 0.6
      };

      commands.spawn((
        Body {
          acceleration: Vec2::new(0.0, -Self::GRAVITY),
          drag: Self::DRAG,
          velocity: Vec2::from_angle(angle) * speed,
        },
        Lifetime::new(Self::LIFETIME),
        Sprite::from_color(ink, Vec2::splat(2.0)),
        Transform::from_translation(origin.extend(5.0)),
      ));
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn spawn() {
    let mut world = World::new();

    Burst::spawn(&mut world.commands(), Vec2::new(1.0, 2.0), Ink::Gold, 2);

    world.flush();

    let mut sparks = world
      .query_filtered::<(&Body, &Transform), With<Lifetime>>()
      .iter(&world)
      .map(|(body, transform)| (body.velocity.x.round(), transform.translation))
      .collect::<Vec<(f32, Vec3)>>();

    sparks.sort_by(|a, b| a.0.total_cmp(&b.0));

    assert_eq!(
      sparks,
      [
        (-42.0, Vec3::new(1.0, 2.0, 5.0)),
        (70.0, Vec3::new(1.0, 2.0, 5.0)),
      ],
    );
  }
}
