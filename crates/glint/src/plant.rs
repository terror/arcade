use super::*;

#[derive(Clone, Copy, Component, Debug, PartialEq)]
pub(crate) struct Plant {
  pub(crate) kind: Kind,
  pub(crate) need: f32,
  pub(crate) patience: f32,
  pub(crate) span: f32,
}

impl Plant {
  const BUD: f32 = 1.0 / 3.0;

  const ENCORE: f32 = 0.9;

  const FRANTIC: f32 = 0.25;

  const JOLT: f32 = 3.0;

  const LIFT: f32 = 160.0;

  const MOURN: f32 = 1.2;

  const SHOOT: f32 = 2.0 / 3.0;

  const UNEASY: f32 = 0.5;

  pub(crate) fn look(self) -> Look {
    Look {
      kind: self.kind,
      mood: self.mood(),
      stage: self.stage(),
    }
  }

  fn mood(self) -> Mood {
    let ease = self.patience / self.span;

    if ease > Self::UNEASY {
      Mood::Calm
    } else if ease > Self::FRANTIC {
      Mood::Uneasy
    } else {
      Mood::Frantic
    }
  }

  pub(crate) fn new(kind: Kind, patience: f32) -> Self {
    Self {
      kind,
      need: kind.need(),
      patience,
      span: patience,
    }
  }

  fn soak(&mut self, lit: bool, delta: f32) {
    if lit == self.kind.sunny() {
      self.need -= delta;
    } else {
      self.patience -= delta;
    }
  }

  fn stage(self) -> Stage {
    let left = self.need / self.kind.need();

    if left > Self::SHOOT {
      Stage::Sprout
    } else if left > Self::BUD {
      Stage::Shoot
    } else {
      Stage::Bud
    }
  }

  pub(crate) fn tend(
    mirrors: Res<Mirrors>,
    skin: Res<Skin>,
    time: Res<Time>,
    mut commands: Commands,
    mut plants: Query<(Entity, &Plot, &mut Plant)>,
    mut shake: ResMut<Shake>,
    mut tally: ResMut<Tally>,
  ) {
    if tally.wilted >= Tally::LIMIT {
      return;
    }

    let mut next = Tally { lit: 0, ..*tally };

    for (entity, plot, mut plant) in &mut plants {
      let lit = mirrors.beam().lights(plot.0);

      let origin = House::GRID.center(plot.0).as_vec2();

      let before = plant.look();

      plant.soak(lit, time.delta_secs());

      let look = if plant.need <= 0.0 {
        next.bloomed += 1;
        next.score += plant.kind.points();

        Burst::spawn(&mut commands, origin, Ink::Gold, 8);

        commands.spawn(Sound::Coin);

        commands.entity(entity).remove::<Plant>().insert((
          Body {
            acceleration: Vec2::Y * Self::LIFT,
            ..default()
          },
          Lifetime::new(Self::ENCORE),
        ));

        Look {
          kind: plant.kind,
          mood: Mood::Calm,
          stage: Stage::Bloom,
        }
      } else if plant.patience <= 0.0 {
        next.wilted = next.wilted.saturating_add(1).min(Tally::LIMIT);

        shake.jolt(Self::JOLT);

        Burst::spawn(&mut commands, origin, Ink::Slate, 6);

        commands.spawn(Sound::Hurt);

        commands
          .entity(entity)
          .remove::<Plant>()
          .insert(Lifetime::new(Self::MOURN));

        Look {
          kind: plant.kind,
          mood: Mood::Spent,
          stage: Stage::Wilt,
        }
      } else {
        if lit && plant.kind.sunny() {
          next.lit += 1;
        }

        plant.look()
      };

      if look != before {
        commands.entity(entity).insert(skin.pose(look));
      }
    }

    tally.set_if_neq(next);
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, std::time::Duration};

  #[test]
  fn look() {
    #[track_caller]
    fn case(need: f32, patience: f32, expected: (Mood, Stage)) {
      let look = Plant {
        need,
        patience,
        ..Plant::new(Kind::Seedling, 12.0)
      }
      .look();

      assert_eq!(
        (look.kind, look.mood, look.stage),
        (Kind::Seedling, expected.0, expected.1)
      );
    }

    case(3.0, 12.0, (Mood::Calm, Stage::Sprout));
    case(2.0, 6.0, (Mood::Uneasy, Stage::Shoot));
    case(1.0, 3.0, (Mood::Frantic, Stage::Bud));
  }

  #[test]
  fn tend() {
    #[track_caller]
    fn case(
      kind: Kind,
      lit: bool,
      state: (f32, f32, u8),
      expected: (Option<(f32, f32)>, Tally, [bool; 3]),
      cues: &[Sound],
    ) {
      let mut world = World::new();

      let mut time = Time::<()>::default();
      time.advance_by(Duration::from_millis(500));

      let (need, patience, wilted) = state;

      world.insert_resource(Tally {
        lit: 5,
        wilted,
        ..default()
      });

      world.insert_resource(time);
      world.init_resource::<Mirrors>();
      world.init_resource::<Shake>();
      world.init_resource::<Skin>();

      let plant = world
        .spawn((
          Plant {
            need,
            patience,
            ..Plant::new(kind, 12.0)
          },
          Plot(if lit {
            I16Vec2::new(4, 5)
          } else {
            I16Vec2::new(3, 2)
          }),
        ))
        .id();

      world.run_system_once(Plant::tend).unwrap();

      assert_eq!(
        world
          .query::<&Sound>()
          .iter(&world)
          .copied()
          .collect::<Vec<Sound>>(),
        cues,
      );

      assert_eq!(
        (
          world
            .get::<Plant>(plant)
            .map(|plant| (plant.need, plant.patience)),
          *world.resource::<Tally>(),
          [
            world.get::<Body>(plant).is_some(),
            world.get::<Lifetime>(plant).is_some(),
            world.get::<Sprite>(plant).is_some(),
          ],
        ),
        expected,
      );
    }

    let tally = |bloomed, lit, score, wilted| Tally {
      bloomed,
      kindled: 0,
      lit,
      score,
      wilted,
    };

    case(
      Kind::Seedling,
      true,
      (3.0, 12.0, 0),
      (Some((2.5, 12.0)), tally(0, 1, 0, 0), [false; 3]),
      &[],
    );

    case(
      Kind::Seedling,
      false,
      (3.0, 12.0, 0),
      (Some((3.0, 11.5)), tally(0, 0, 0, 0), [false; 3]),
      &[],
    );

    case(
      Kind::Seedling,
      true,
      (2.25, 12.0, 0),
      (Some((1.75, 12.0)), tally(0, 1, 0, 0), [false, false, true]),
      &[],
    );

    case(
      Kind::Seedling,
      true,
      (0.5, 12.0, 0),
      (None, tally(1, 0, 10, 0), [true; 3]),
      &[Sound::Coin],
    );

    case(
      Kind::Seedling,
      false,
      (3.0, 0.5, 2),
      (None, tally(0, 0, 0, 3), [false, true, true]),
      &[Sound::Hurt],
    );

    case(
      Kind::Seedling,
      false,
      (3.0, 0.5, 3),
      (Some((3.0, 0.5)), tally(0, 5, 0, 3), [false; 3]),
      &[],
    );

    case(
      Kind::Mushroom,
      true,
      (8.0, 12.0, 0),
      (Some((8.0, 11.5)), tally(0, 0, 0, 0), [false; 3]),
      &[],
    );

    case(
      Kind::Mushroom,
      false,
      (0.5, 12.0, 0),
      (None, tally(1, 0, 20, 0), [true; 3]),
      &[Sound::Coin],
    );
  }
}
