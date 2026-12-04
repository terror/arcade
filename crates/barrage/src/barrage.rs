use super::*;

pub(crate) struct Barrage;

impl Barrage {
  fn reset(
    ship: Single<&mut Transform, With<Ship>>,
    skin: Res<Skin>,
    transients: Query<Entity, With<Transient>>,
    mut commands: Commands,
    mut progress: ResMut<Progress>,
    mut reload: ResMut<Reload>,
    mut swarm: ResMut<Swarm>,
  ) {
    let mut ship = ship.into_inner();

    ship.translation.x = 0.0;
    *progress = Progress::default();
    *reload = Reload::default();
    *swarm = Swarm::default();

    for transient in &transients {
      commands.entity(transient).despawn();
    }

    Swarm::spawn(&mut commands, &skin);
  }
}

impl Plugin for Barrage {
  fn build(&self, app: &mut App) {
    app
      .init_resource::<Progress>()
      .init_resource::<Reload>()
      .init_resource::<Swarm>()
      .add_systems(Startup, Sky::setup)
      .add_systems(OnEnter(Phase::Playing), Self::reset)
      .add_systems(
        FixedUpdate,
        (
          Ship::steer,
          Ship::fire,
          Swarm::march,
          Swarm::bomb,
          Shot::fly,
          Bomb::fall,
          Swarm::advance,
        )
          .chain()
          .run_if(in_state(Phase::Playing)),
      )
      .add_systems(
        Update,
        (Hud::sync, Progress::judge).run_if(resource_changed::<Progress>),
      );
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn reset() {
    let mut world = World::new();

    world.init_resource::<Reload>();
    world.init_resource::<Skin>();

    world.insert_resource(Progress {
      dodged: 4,
      lives: 0,
      score: 30,
      wave: 2,
    });

    world.insert_resource(Swarm {
      descent: 9.0,
      ..default()
    });

    world.spawn(Bomb);
    world.spawn(Shot);
    world.spawn(Drone { column: 0, row: 0 });

    let ship = world
      .spawn((Ship, Transform::from_xyz(50.0, 0.0, 0.0)))
      .id();

    world.run_system_once(Barrage::reset).unwrap();

    let counts = (
      world.query::<&Transient>().iter(&world).count(),
      world.query::<&Drone>().iter(&world).count(),
    );

    assert_eq!(
      (
        world.get::<Transform>(ship).unwrap().translation.x,
        *world.resource::<Progress>(),
        world.resource::<Swarm>(),
        counts,
      ),
      (0.0, Progress::default(), &Swarm::default(), (32, 32)),
    );
  }
}
