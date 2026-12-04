use super::*;

pub(crate) struct Glint;

impl Glint {
  fn reset(
    plots: Query<Entity, With<Plot>>,
    mut commands: Commands,
    mut cursor: ResMut<Cursor>,
    mut mirrors: ResMut<Mirrors>,
    mut sower: ResMut<Sower>,
    mut tally: ResMut<Tally>,
  ) {
    *cursor = Cursor::default();
    *mirrors = Mirrors::default();
    *sower = Sower::default();
    *tally = Tally::default();

    for plot in &plots {
      commands.entity(plot).despawn();
    }
  }
}

impl Plugin for Glint {
  fn build(&self, app: &mut App) {
    app
      .init_resource::<Cursor>()
      .init_resource::<Mirrors>()
      .init_resource::<Sower>()
      .init_resource::<Tally>()
      .add_systems(Startup, House::setup)
      .add_systems(OnEnter(Phase::Playing), Self::reset)
      .add_systems(
        FixedUpdate,
        (Sower::sow, Plant::tend, Tally::judge)
          .chain()
          .run_if(in_state(Phase::Playing)),
      )
      .add_systems(
        Update,
        (
          Cursor::steer.run_if(in_state(Phase::Playing)),
          (
            Cursor::draw.run_if(resource_changed::<Cursor>),
            Mirrors::draw.run_if(resource_changed::<Mirrors>),
            Hint::seek,
            Hud::sync.run_if(
              resource_changed::<Cursor>
                .or_eager(resource_changed::<Mirrors>)
                .or_eager(resource_changed::<Tally>),
            ),
          ),
        )
          .chain(),
      );
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, std::time::Duration};

  #[test]
  fn reset() {
    let mut world = World::new();

    let mut mirrors = Mirrors::default();
    mirrors.flip(Mirrors::ENTRY);

    world.insert_resource(Cursor(I16Vec2::new(5, 5)));
    world.insert_resource(mirrors);

    world.insert_resource(Sower {
      sown: 9,
      ..default()
    });

    world.insert_resource(Tally {
      bloomed: 4,
      kindled: 1,
      lit: 2,
      score: 50,
      wilted: 3,
    });

    world.spawn(Plot(I16Vec2::ZERO));

    world.run_system_once(Glint::reset).unwrap();

    let plots = world.query::<&Plot>().iter(&world).count();

    assert_eq!(
      (
        world.resource::<Cursor>(),
        world.resource::<Mirrors>(),
        world.resource::<Sower>(),
        world.resource::<Tally>(),
        plots,
      ),
      (
        &Cursor::default(),
        &Mirrors::default(),
        &Sower::default(),
        &Tally::default(),
        0,
      ),
    );
  }

  #[test]
  fn session() {
    #[track_caller]
    fn case(flip: bool, ticks: usize, expected: Tally) {
      let mut world = World::new();

      let mut time = Time::<()>::default();
      time.advance_by(Duration::from_millis(125));

      let mut mirrors = Mirrors::default();

      if flip {
        mirrors.flip(Cursor::default().0);
      }

      world.insert_resource(Rng::new(1));
      world.insert_resource(mirrors);
      world.insert_resource(time);
      world.init_resource::<Shake>();
      world.init_resource::<Skin>();
      world.init_resource::<Sower>();
      world.init_resource::<Tally>();

      for _ in 0..ticks {
        world.run_system_once(Sower::sow).unwrap();
        world.run_system_once(Plant::tend).unwrap();
      }

      assert_eq!(*world.resource::<Tally>(), expected);
    }

    let tally = |bloomed, lit, score, wilted| Tally {
      bloomed,
      kindled: 0,
      lit,
      score,
      wilted,
    };

    case(false, 10, tally(0, 0, 0, 0));
    case(true, 10, tally(0, 1, 0, 0));
    case(true, 27, tally(1, 0, 10, 0));
    case(false, 40, tally(0, 1, 0, 0));
    case(false, 194, tally(1, 0, 10, 2));
    case(false, 195, tally(1, 0, 10, 3));
  }
}
