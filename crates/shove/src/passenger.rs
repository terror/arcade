use super::*;

#[derive(Component)]
#[require(Transient)]
pub(crate) struct Passenger(pub(crate) u32);

impl Passenger {
  const DROPS: u8 = 10;

  const LAYER: f32 = 3.0;

  const PLUNGE: f32 = 0.1;

  const WIGGLE: f32 = 0.35;

  pub(crate) fn draw(
    raft: Res<Raft>,
    skin: Res<Skin>,
    mut commands: Commands,
    mut passengers: Query<(Entity, &Passenger, &mut Glide)>,
  ) {
    let mut aboard = HashSet::new();

    for (entity, passenger, mut glide) in &mut passengers {
      let riding = raft
        .critters
        .iter()
        .find(|critter| critter.id == passenger.0);

      let sunk = raft.sunk.iter().find(|critter| critter.id == passenger.0);

      if let Some(critter) = riding.or(sunk) {
        glide.target = Board::spot(critter.cell);
      }

      if riding.is_some() {
        aboard.insert(passenger.0);
      } else {
        Burst::spawn(&mut commands, glide.target, Ink::Aqua, Self::DROPS);

        commands
          .entity(entity)
          .remove::<(Passenger, Spot)>()
          .insert(Lifetime::new(Self::PLUNGE));
      }
    }

    for critter in &raft.critters {
      if aboard.contains(&critter.id) {
        continue;
      }

      let frames = skin.frames(critter.kind);

      let target = Board::spot(critter.cell);

      commands.spawn((
        Passenger(critter.id),
        Sprite::from_image(frames.first().cloned().unwrap_or_default()),
        Animation::new(frames, Self::WIGGLE),
        Glide {
          speed: Board::SLIDE,
          target,
        },
        Spot("critter"),
        Transform::from_translation(target.extend(Self::LAYER)),
      ));
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn draw() {
    let mut world = World::new();

    world.init_resource::<Skin>();

    let critter = |id, x| Critter {
      cell: I16Vec2::new(x, 4),
      dazed: false,
      id,
      kind: Kind::Crab,
    };

    world.insert_resource(Raft {
      critters: vec![critter(1, 6), critter(3, 2)],
      sunk: vec![critter(2, 9)],
      ..default()
    });

    let [riding, sunk] = [1, 2].map(|id| {
      world
        .spawn((
          Passenger(id),
          Glide {
            speed: 0.0,
            target: Vec2::ZERO,
          },
          Spot("foo"),
        ))
        .id()
    });

    world.run_system_once(Passenger::draw).unwrap();

    let mut passengers = world
      .query::<(&Passenger, &Glide)>()
      .iter(&world)
      .map(|(passenger, glide)| (passenger.0, glide.target))
      .collect::<Vec<(u32, Vec2)>>();

    passengers.sort_by_key(|(id, _)| *id);

    let mut spots = world
      .query::<&Spot>()
      .iter(&world)
      .map(|spot| spot.0)
      .collect::<Vec<&str>>();

    spots.sort_unstable();

    assert_eq!(
      (
        passengers,
        world.get::<Glide>(riding).unwrap().speed,
        world.get::<Glide>(sunk).unwrap().target,
        world.get::<Transient>(sunk).is_some(),
        world.query::<&Lifetime>().iter(&world).count(),
        spots,
      ),
      (
        vec![(1, Vec2::new(40.0, 0.0)), (3, Vec2::new(-40.0, 0.0))],
        0.0,
        Vec2::new(94.0, 0.0),
        true,
        11,
        vec!["critter", "foo"],
      ),
    );
  }
}
