use super::*;

pub(crate) struct Shove;

impl Shove {
  fn reset(
    frog: Single<(&mut Glide, &mut Transform), With<Frog>>,
    skin: Res<Skin>,
    transients: Query<Entity, With<Transient>>,
    mut commands: Commands,
    mut raft: ResMut<Raft>,
    mut tempo: ResMut<Tempo>,
  ) {
    let (mut glide, mut transform) = frog.into_inner();

    *raft = Raft::default();
    *tempo = Tempo::default();

    let home = Board::spot(raft.frog);

    glide.target = home;
    transform.translation = home.extend(Frog::LAYER);

    for transient in &transients {
      commands.entity(transient).despawn();
    }

    Plank::spawn(&mut commands, &skin);
  }
}

impl Plugin for Shove {
  fn build(&self, app: &mut App) {
    app
      .init_resource::<Raft>()
      .init_resource::<Tempo>()
      .add_systems(Startup, Board::setup)
      .add_systems(OnEnter(Phase::Playing), Self::reset)
      .add_systems(
        FixedUpdate,
        (Raft::advance, Raft::judge)
          .chain()
          .run_if(in_state(Phase::Playing)),
      )
      .add_systems(
        Update,
        (
          Tempo::listen.run_if(in_state(Phase::Playing)),
          (
            Frog::draw,
            Hud::sync,
            Passenger::draw,
            Plank::draw,
            Ripple::draw,
          )
            .run_if(resource_changed::<Raft>),
        ),
      );
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn reset() {
    let mut world = World::new();

    world.init_resource::<Skin>();

    world.insert_resource(Raft {
      beats: 9,
      critters: Vec::new(),
      frog: I16Vec2::new(-1, 4),
      planks: HashMap::new(),
      score: 30,
      ..default()
    });

    world.insert_resource(Tempo {
      queue: vec![None].into(),
      ..default()
    });

    world.spawn(Passenger(0));
    world.spawn(Plank(I16Vec2::ZERO));
    world.spawn(Ripple);

    let frog = world
      .spawn((
        Frog,
        Glide {
          speed: 0.0,
          target: Vec2::new(-94.0, 0.0),
        },
        Transform::from_xyz(-80.0, 0.0, 4.0),
      ))
      .id();

    world.run_system_once(Shove::reset).unwrap();

    let counts = (
      world.query::<&Transient>().iter(&world).count(),
      world.query::<&Plank>().iter(&world).count(),
    );

    assert_eq!(
      (
        world.resource::<Raft>(),
        world.resource::<Tempo>(),
        counts,
        world.get::<Glide>(frog).unwrap().target,
        world.get::<Transform>(frog).unwrap().translation,
      ),
      (
        &Raft::default(),
        &Tempo::default(),
        (81, 81),
        Vec2::ZERO,
        Vec3::new(0.0, 0.0, 4.0),
      ),
    );
  }
}
