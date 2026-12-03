use super::*;

#[derive(Component)]
#[require(Transient)]
pub(crate) struct Omen {
  fuse: Timer,
  origin: Vec2,
}

impl Omen {
  const BLINK: f32 = 0.25;

  const MARK: Vec2 = Vec2::new(150.0, 90.0);

  pub(crate) const OPENING: Vec2 = Vec2::new(-Self::START, 0.0);

  const SPAN: f32 = 78.0;

  const START: f32 = 172.0;

  const WARNING: f32 = 1.0;

  pub(crate) fn bundle(skin: &Skin, origin: Vec2) -> impl Bundle {
    (
      Omen {
        fuse: Clock::once(Self::WARNING),
        origin,
      },
      Sprite::from_image(skin.omen.clone()),
      Transform::from_translation(
        origin.clamp(-Self::MARK, Self::MARK).extend(5.0),
      ),
    )
  }

  fn entry(rng: &mut Rng) -> Vec2 {
    let side = if rng.roll() < 0.5 { -1.0 } else { 1.0 };

    Vec2::new(side * Self::START, (rng.roll() * 2.0 - 1.0) * Self::SPAN)
  }

  pub(crate) fn scramble(
    skin: Res<Skin>,
    time: Res<Time>,
    mut clock: ResMut<Clock>,
    mut commands: Commands,
    mut rng: ResMut<Rng>,
    mut round: ResMut<Round>,
  ) {
    if !clock.raid.tick(time.delta()).just_finished() {
      return;
    }

    let stage = round.stage();

    let origin = if round.sorties == 0 {
      Self::OPENING
    } else {
      Self::entry(&mut rng)
    };

    commands.spawn(Self::bundle(&skin, origin));

    if stage.pair(round.sorties) {
      commands.spawn(Self::bundle(
        &skin,
        Vec2::new(-origin.x, Self::entry(&mut rng).y),
      ));
    }

    commands.spawn(Sound::Blip);

    round.sorties += 1;
    clock.raid = Clock::once(stage.interval());
  }

  pub(crate) fn warn(
    flock: Query<(&Body, &Transform), With<Starling>>,
    round: Res<Round>,
    skin: Res<Skin>,
    time: Res<Time>,
    mut commands: Commands,
    mut omens: Query<(Entity, &mut Omen, &mut Visibility)>,
  ) {
    let stage = round.stage();

    for (entity, mut omen, mut visibility) in &mut omens {
      if omen.fuse.tick(time.delta()).just_finished() {
        let points = flock
          .iter()
          .map(|(_, transform)| transform.translation.xy())
          .collect::<Vec<Vec2>>();

        let center = Starling::mean(points.iter().copied()).unwrap_or_default();

        let mark = points
          .into_iter()
          .min_by(|a, b| a.distance(center).total_cmp(&b.distance(center)))
          .unwrap_or_default();

        let drift = Starling::mean(flock.iter().map(|(body, _)| body.velocity))
          .unwrap_or_default();

        let flight = omen.origin.distance(mark) / stage.speed();

        let target = mark + drift * flight * stage.lead();

        commands.entity(entity).despawn();

        commands.spawn(Hawk::bundle(
          &skin,
          omen.origin,
          (target - omen.origin).normalize_or(Vec2::X) * stage.speed(),
        ));

        commands.spawn(Sound::Slide);
      } else {
        let shown = omen.fuse.elapsed_secs() % Self::BLINK < Self::BLINK * 0.6;

        visibility.set_if_neq(if shown {
          Visibility::Inherited
        } else {
          Visibility::Hidden
        });
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  fn world(round: Round, elapsed: u64) -> World {
    let mut world = World::new();

    let mut time = Time::<()>::default();
    time.advance_by(Duration::from_millis(elapsed));

    world.insert_resource(Rng::new(1));
    world.insert_resource(round);
    world.insert_resource(time);
    world.init_resource::<Clock>();
    world.init_resource::<Skin>();

    world
  }

  #[test]
  fn scramble() {
    #[track_caller]
    fn case(
      round: Round,
      elapsed: u64,
      expected: (Vec<Vec2>, u32, f32),
      cues: &[Sound],
    ) {
      let mut world = world(round, elapsed);

      world.run_system_once(Omen::scramble).unwrap();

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
            .query_filtered::<&Transform, With<Omen>>()
            .iter(&world)
            .map(|transform| transform.translation.xy())
            .collect::<Vec<Vec2>>(),
          world.resource::<Round>().sorties,
          world.resource::<Clock>().raid.duration().as_secs_f32(),
        ),
        expected,
      );
    }

    let dusk = Round {
      elapsed: Duration::from_secs(60),
      sorties: 2,
      ..default()
    };

    case(Round::default(), 2000, (vec![], 0, 3.0), &[]);
    case(
      Round::default(),
      3000,
      (vec![Vec2::new(-150.0, 0.0)], 1, 5.0),
      &[Sound::Blip],
    );
    case(
      dusk,
      3000,
      (
        vec![Vec2::new(-150.0, -75.54346), Vec2::new(150.0, -66.82892)],
        3,
        4.0,
      ),
      &[Sound::Blip],
    );
  }

  #[test]
  fn warn() {
    #[track_caller]
    fn case(
      origin: Vec2,
      elapsed: u64,
      expected: (Vec<Visibility>, Vec<(Vec2, Vec2, bool)>),
      cues: &[Sound],
    ) {
      let mut world = world(Round::default(), elapsed);

      world.spawn(Omen::bundle(&Skin::default(), origin));

      for (x, climb) in [(0.0, 60.0), (10.0, 0.0), (50.0, 0.0)] {
        world.spawn((
          Starling,
          Body {
            velocity: Vec2::new(0.0, climb),
            ..default()
          },
          Transform::from_xyz(x, 0.0, 0.0),
        ));
      }

      world.run_system_once(Omen::warn).unwrap();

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
            .query_filtered::<&Visibility, With<Omen>>()
            .iter(&world)
            .copied()
            .collect::<Vec<Visibility>>(),
          world
            .query_filtered::<(&Transform, &Body, &Sprite), With<Hawk>>()
            .iter(&world)
            .map(|(transform, body, sprite)| {
              (transform.translation.xy(), body.velocity, sprite.flip_x)
            })
            .collect::<Vec<(Vec2, Vec2, bool)>>(),
        ),
        expected,
      );
    }

    case(
      Omen::OPENING,
      100,
      (vec![Visibility::Inherited], vec![]),
      &[],
    );
    case(Omen::OPENING, 200, (vec![Visibility::Hidden], vec![]), &[]);

    case(
      Omen::OPENING,
      1000,
      (
        vec![],
        vec![(Omen::OPENING, Vec2::new(189.73738, 9.986_178), false)],
      ),
      &[Sound::Slide],
    );

    case(
      -Omen::OPENING,
      1000,
      (
        vec![],
        vec![(-Omen::OPENING, Vec2::new(-189.73738, 9.986_178), true)],
      ),
      &[Sound::Slide],
    );
  }
}
