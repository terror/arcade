use super::*;

#[derive(Component)]
#[require(Transient)]
pub(crate) struct Plank(pub(crate) I16Vec2);

impl Plank {
  const BLINK: f32 = 0.2;

  const DROPS: u8 = 6;

  const LAYER: f32 = 1.0;

  pub(crate) const ROTTEN: [Ink; 3] = [Ink::Wine, Ink::Cherry, Ink::Night];

  pub(crate) const SOUND: [Ink; 3] = [Ink::Ember, Ink::Gold, Ink::Wine];

  pub(crate) fn bitmap(inks: [Ink; 3]) -> Bitmap {
    let [base, light, dark] = inks;

    let mut bitmap = Bitmap::new(20, 20);

    bitmap.fill(0, 0, 20, 20, base);

    for top in [0, 10] {
      bitmap.fill(0, top, 20, 1, light);
      bitmap.fill(0, top + 9, 20, 1, dark);
    }

    bitmap.fill(19, 0, 1, 20, dark);

    for (left, top) in [(2, 4), (16, 14)] {
      bitmap.fill(left, top, 1, 1, dark);
    }

    bitmap
  }

  pub(crate) fn draw(
    planks: Query<(Entity, &Plank, Has<Animation>)>,
    raft: Res<Raft>,
    skin: Res<Skin>,
    mut commands: Commands,
  ) {
    for (entity, plank, rotting) in &planks {
      match raft.planks.get(&plank.0) {
        None => {
          commands.entity(entity).despawn();

          Burst::spawn(
            &mut commands,
            Board::spot(plank.0),
            Ink::Aqua,
            Self::DROPS,
          );
        }
        Some(Some(_)) if !rotting => {
          commands.entity(entity).insert(Animation::new(
            vec![skin.plank.clone(), skin.rotten.clone()],
            Self::BLINK,
          ));
        }
        Some(_) => {}
      }
    }
  }

  pub(crate) fn spawn(commands: &mut Commands, skin: &Skin) {
    for cell in Board::GRID.cells() {
      commands.spawn((
        Plank(cell),
        Sprite::from_image(skin.plank.clone()),
        Transform::from_translation(Board::spot(cell).extend(Self::LAYER)),
      ));
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn bitmap() {
    let bitmap = Plank::bitmap(Plank::SOUND);

    assert_eq!(
      (bitmap.width(), bitmap.height(), bitmap.pixels().count()),
      (20, 20, 400),
    );
  }

  #[test]
  fn draw() {
    let mut world = World::new();

    world.init_resource::<Skin>();

    let mut raft = Raft::default();
    raft.planks.remove(&I16Vec2::new(0, 0));
    raft.planks.insert(I16Vec2::new(1, 0), Some(2));

    world.insert_resource(raft);

    world
      .run_system_once(|mut commands: Commands, skin: Res<Skin>| {
        Plank::spawn(&mut commands, &skin);
      })
      .unwrap();

    world.run_system_once(Plank::draw).unwrap();

    assert_eq!(
      (
        world.query::<&Plank>().iter(&world).count(),
        world
          .query_filtered::<&Plank, With<Animation>>()
          .iter(&world)
          .map(|plank| (plank.0.x, plank.0.y))
          .collect::<Vec<(i16, i16)>>(),
        world.query::<&Lifetime>().iter(&world).count(),
      ),
      (80, vec![(1, 0)], 6),
    );
  }
}
