use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Resource)]
pub(crate) struct Course {
  pub(crate) count: u16,
  pub(crate) top: Vec2,
}

impl Course {
  const AMBLE: f32 = 10.0;

  const DECOY: f32 = 80.0;

  const GAP: f32 = 52.0;

  const HORIZON: f32 = 100.0;

  const HURRY: f32 = 20.0;

  const MENACE: f32 = 0.6;

  pub(crate) const OPENING: [I16Vec2; 4] = [
    I16Vec2::new(0, -30),
    I16Vec2::new(-58, 12),
    I16Vec2::new(58, 12),
    I16Vec2::new(0, 56),
  ];

  const RAMP: u16 = 100;

  const RESTLESS: f32 = 0.5;

  const SAFE: f32 = 0.12;

  const SPREAD: f32 = 40.0;

  const STRETCH: f32 = 22.0;

  const SWARM: f32 = 0.6;

  const TRIM: f32 = 0.8;

  const WIDEN: f32 = 30.0;

  pub(crate) fn extend(
    skin: Res<Skin>,
    mut commands: Commands,
    mut course: ResMut<Course>,
    mut rng: ResMut<Rng>,
  ) {
    course.fill(&mut commands, &mut rng, &skin);
  }

  pub(crate) fn fill(
    &mut self,
    commands: &mut Commands,
    rng: &mut Rng,
    skin: &Skin,
  ) {
    while self.top.y < Self::HORIZON {
      self.spawn(commands, rng, skin);
    }
  }

  fn garnish(
    self,
    commands: &mut Commands,
    rng: &mut Rng,
    skin: &Skin,
    at: Vec2,
  ) {
    if rng.roll() < Self::SWARM {
      Firefly::spawn(
        commands,
        skin,
        (self.top + at) / 2.0 + Vec2::new((rng.roll() - 0.5) * 32.0, 8.0),
      );
    }

    if rng.roll() < Self::MENACE * (self.stage() - Self::SAFE) {
      let x = if at.x > 0.0 {
        at.x - Self::DECOY
      } else {
        at.x + Self::DECOY
      };

      Lantern {
        drift: 0.0,
        fuel: Lantern::FUEL,
        kind: Kind::Zapper,
      }
      .spawn(commands, skin, Vec2::new(x, at.y + rng.roll() * 14.0));
    }
  }

  fn plan(self, rng: &mut Rng) -> (Vec2, Lantern) {
    let stage = self.stage();

    let side = if rng.roll() < 0.5 { -1.0 } else { 1.0 };

    let offset =
      side * (Self::SPREAD + Self::WIDEN * stage) * (0.4 + 0.6 * rng.roll());

    let x = if (self.top.x + offset).abs() > Lantern::LIMIT {
      self.top.x - offset
    } else {
      self.top.x + offset
    };

    let drift = if rng.roll() < Self::RESTLESS * stage {
      side * (Self::AMBLE + Self::HURRY * stage)
    } else {
      0.0
    };

    (
      Vec2::new(x, self.top.y + Self::GAP + Self::STRETCH * stage),
      Lantern {
        drift,
        fuel: Lantern::FUEL - Self::TRIM * stage,
        kind: Kind::Lamp,
      },
    )
  }

  pub(crate) fn spawn(
    &mut self,
    commands: &mut Commands,
    rng: &mut Rng,
    skin: &Skin,
  ) -> Entity {
    let (at, lantern) =
      if let Some(home) = Self::OPENING.get(usize::from(self.count)) {
        let fuel = if self.count == 0 {
          Lantern::PATIENCE
        } else {
          Lantern::FUEL
        };

        (
          home.as_vec2(),
          Lantern {
            drift: 0.0,
            fuel,
            kind: Kind::Lamp,
          },
        )
      } else {
        let (at, lantern) = self.plan(rng);
        self.garnish(commands, rng, skin, at);
        (at, lantern)
      };

    self.count = self.count.saturating_add(1);
    self.top = at;

    lantern.spawn(commands, skin, at)
  }

  fn stage(self) -> f32 {
    f32::from(self.count.saturating_sub(4).min(Self::RAMP))
      / f32::from(Self::RAMP)
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  fn lanterns(world: &mut World) -> Vec<(f32, f32, Lantern)> {
    let mut lanterns = world
      .query::<(&Lantern, &Transform)>()
      .iter(world)
      .map(|(lantern, transform)| {
        (transform.translation.x, transform.translation.y, *lantern)
      })
      .collect::<Vec<(f32, f32, Lantern)>>();

    lanterns.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.total_cmp(&b.0)));

    lanterns
  }

  fn world(course: Course, seed: u32) -> World {
    let mut world = World::new();

    world.insert_resource(course);
    world.insert_resource(Rng::new(seed));
    world.init_resource::<Skin>();

    world
  }

  #[test]
  fn extend_opening() {
    let mut world = world(Course::default(), 1);

    world.run_system_once(Course::extend).unwrap();

    let lamp = |fuel| Lantern {
      drift: 0.0,
      fuel,
      kind: Kind::Lamp,
    };

    assert_eq!(
      (
        lanterns(&mut world),
        *world.resource::<Course>(),
        world.query::<&Firefly>().iter(&world).count(),
      ),
      (
        vec![
          (0.0, -30.0, lamp(20.0)),
          (-58.0, 12.0, lamp(3.0)),
          (58.0, 12.0, lamp(3.0)),
          (0.0, 56.0, lamp(3.0)),
          (-16.377_93, 108.0, lamp(3.0)),
        ],
        Course {
          count: 5,
          top: Vec2::new(-16.377_93, 108.0),
        },
        1,
      ),
    );
  }

  #[test]
  fn extend_late() {
    let mut world = world(
      Course {
        count: 104,
        top: Vec2::new(100.0, 90.0),
      },
      12,
    );

    world.run_system_once(Course::extend).unwrap();

    assert_eq!(
      (
        lanterns(&mut world),
        *world.resource::<Course>(),
        world.query::<&Firefly>().iter(&world).count(),
      ),
      (
        vec![
          (
            63.461_7,
            164.0,
            Lantern {
              drift: -30.0,
              fuel: 2.2,
              kind: Kind::Lamp,
            },
          ),
          (
            -16.538_3,
            165.732_91,
            Lantern {
              drift: 0.0,
              fuel: 3.0,
              kind: Kind::Zapper,
            },
          ),
        ],
        Course {
          count: 105,
          top: Vec2::new(63.461_7, 164.0),
        },
        1,
      ),
    );
  }

  #[test]
  fn extend_idle() {
    let course = Course {
      count: 9,
      top: Vec2::new(0.0, 100.0),
    };

    let mut world = world(course, 1);

    world.run_system_once(Course::extend).unwrap();

    assert_eq!(
      (
        world.query::<&Prop>().iter(&world).count(),
        *world.resource::<Course>()
      ),
      (0, course),
    );
  }
}
