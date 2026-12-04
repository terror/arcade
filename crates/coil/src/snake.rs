use super::*;

#[derive(Debug, PartialEq, Resource)]
pub(crate) struct Snake {
  pub(crate) body: VecDeque<I16Vec2>,
  pub(crate) heading: Direction,
  pub(crate) turns: VecDeque<Direction>,
}

impl Snake {
  const BUFFER: usize = 2;

  const LENGTH: i16 = 3;

  const MARGIN: i16 = 3;

  const PACE: u64 = 125;

  const POINTS: u32 = 10;

  const QUICKEN: u64 = 2;

  const SPRINT: u64 = 60;

  fn brink(&self) -> Option<I16Vec2> {
    let head = self
      .body
      .front()
      .copied()
      .filter(|_| self.turns.is_empty())?;

    let ahead = |offset: i16| head + self.heading.vector() * offset;

    if Pit::GRID.contains(ahead(Self::MARGIN + 1)) {
      return None;
    }

    (0..=Self::MARGIN)
      .map(ahead)
      .rfind(|cell| Pit::GRID.contains(*cell))
  }

  pub(crate) fn crawl(
    time: Res<Time>,
    mut berry: ResMut<Berry>,
    mut next: ResMut<NextState<Phase>>,
    mut outcome: ResMut<Outcome>,
    mut pulse: ResMut<Pulse>,
    mut rng: ResMut<Rng>,
    mut snake: ResMut<Snake>,
  ) {
    if !pulse.0.tick(time.delta()).just_finished() {
      return;
    }

    let verdict = match snake.step(berry.0) {
      Step::Ate => {
        pulse.0.set_duration(snake.pace());

        if let Some(cell) = rng.pick(&snake.free()) {
          berry.0 = cell;
          None
        } else {
          Some("YOU WIN")
        }
      }
      Step::Crashed => Some("GAME OVER"),
      Step::Moved => None,
    };

    if let Some(verdict) = verdict {
      outcome.0 = verdict.into();
      next.set(Phase::Over);
    }
  }

  pub(crate) fn draw(
    berry: Res<Berry>,
    pieces: Query<Entity, With<Piece>>,
    skin: Res<Skin>,
    snake: Res<Snake>,
    mut commands: Commands,
  ) {
    for piece in &pieces {
      commands.entity(piece).despawn();
    }

    commands.spawn((
      Piece,
      Spot("berry"),
      Sprite::from_image(skin.berry.clone()),
      Transform::from_translation(
        Pit::GRID.center(berry.0).as_vec2().extend(1.0),
      ),
    ));

    if let Some(brink) = snake.brink() {
      commands.spawn((
        Piece,
        Spot("wall"),
        Transform::from_translation(
          Pit::GRID.center(brink).as_vec2().extend(2.0),
        ),
      ));
    }

    for (index, cell) in snake.body.iter().enumerate() {
      let (image, angle) = if index == 0 {
        (
          skin.head.clone(),
          snake.heading.vector().as_vec2().to_angle() - FRAC_PI_2,
        )
      } else {
        (skin.body.clone(), 0.0)
      };

      let mut piece = commands.spawn((
        Piece,
        Sprite::from_image(image),
        Transform::from_translation(
          Pit::GRID.center(*cell).as_vec2().extend(2.0),
        )
        .with_rotation(Quat::from_rotation_z(angle)),
      ));

      if index == 0 {
        piece.insert(Spot("head"));
      }
    }
  }

  fn eaten(&self) -> u32 {
    u32::try_from(self.body.len())
      .unwrap_or(u32::MAX)
      .saturating_sub(Self::LENGTH.unsigned_abs().into())
  }

  fn free(&self) -> Vec<I16Vec2> {
    Pit::GRID
      .cells()
      .filter(|cell| !self.body.contains(cell))
      .collect()
  }

  pub(crate) fn pace(&self) -> Duration {
    Duration::from_millis(
      Self::PACE
        .saturating_sub(u64::from(self.eaten()) * Self::QUICKEN)
        .max(Self::SPRINT),
    )
  }

  pub(crate) fn score(&self) -> u32 {
    self.eaten().saturating_mul(Self::POINTS)
  }

  pub(crate) fn steer(
    controls: Res<Controls>,
    time: Res<Time<Virtual>>,
    mut commands: Commands,
    mut snake: ResMut<Snake>,
  ) {
    let Some(turn) = controls.turn else {
      return;
    };

    let last = snake.turns.back().copied().unwrap_or(snake.heading);

    if !time.is_paused()
      && turn != last
      && turn != last.opposite()
      && snake.turns.len() < Self::BUFFER
    {
      snake.turns.push_back(turn);
      commands.spawn(Sound::Blip);
    }
  }

  fn step(&mut self, berry: I16Vec2) -> Step {
    if let Some(turn) = self.turns.pop_front() {
      self.heading = turn;
    }

    let Some(head) = self.body.front().map(|head| head + self.heading.vector())
    else {
      return Step::Crashed;
    };

    let ate = head == berry;

    let solid = self.body.len() - usize::from(!ate);

    if !Pit::GRID.contains(head)
      || self.body.iter().take(solid).any(|cell| *cell == head)
    {
      return Step::Crashed;
    }

    self.body.push_front(head);

    if ate {
      Step::Ate
    } else {
      self.body.pop_back();
      Step::Moved
    }
  }
}

impl Default for Snake {
  fn default() -> Self {
    Self {
      body: (0..Self::LENGTH)
        .map(|offset| Pit::START - Direction::Right.vector() * offset)
        .collect(),
      heading: Direction::Right,
      turns: VecDeque::new(),
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  fn snake(heading: Direction, body: &[(i16, i16)]) -> Snake {
    Snake {
      body: body
        .iter()
        .map(|(column, row)| I16Vec2::new(*column, *row))
        .collect(),
      heading,
      turns: VecDeque::new(),
    }
  }

  #[test]
  fn brink() {
    #[track_caller]
    fn case(
      heading: Direction,
      head: (i16, i16),
      turn: Option<Direction>,
      expected: Option<(i16, i16)>,
    ) {
      let mut snake = snake(heading, &[head]);

      snake.turns.extend(turn);

      assert_eq!(
        snake.brink(),
        expected.map(|(column, row)| I16Vec2::new(column, row)),
      );
    }

    case(Direction::Right, (34, 5), None, None);
    case(Direction::Right, (35, 5), None, Some((38, 5)));
    case(Direction::Right, (35, 5), Some(Direction::Up), None);
    case(Direction::Down, (7, 0), None, Some((7, 0)));
    case(Direction::Left, (35, 5), None, None);
  }

  #[test]
  fn crawl() {
    #[track_caller]
    fn case(
      elapsed: u64,
      berry: (i16, i16),
      expected: (&str, bool, Duration, usize),
    ) {
      let mut world = World::new();

      let mut time = Time::<()>::default();
      time.advance_by(Duration::from_millis(elapsed));

      world.insert_resource(Berry(I16Vec2::new(berry.0, berry.1)));
      world.insert_resource(Rng::new(1));
      world.insert_resource(snake(Direction::Right, &[(38, 0), (37, 0)]));
      world.insert_resource(time);
      world.init_resource::<NextState<Phase>>();
      world.init_resource::<Outcome>();
      world.init_resource::<Pulse>();

      world.run_system_once(Snake::crawl).unwrap();

      assert_eq!(
        (
          world.resource::<Outcome>().0.as_str(),
          matches!(
            world.resource::<NextState<Phase>>(),
            NextState::Pending(Phase::Over),
          ),
          world.resource::<Pulse>().0.duration(),
          world.resource::<Snake>().body.len(),
        ),
        expected,
      );
    }

    case(100, (0, 0), ("", false, Duration::from_millis(125), 2));
    case(
      125,
      (0, 0),
      ("GAME OVER", true, Duration::from_millis(125), 2),
    );
  }

  #[test]
  fn crawl_relocates_berry() {
    let mut world = World::new();

    let mut time = Time::<()>::default();
    time.advance_by(Duration::from_millis(125));

    world.insert_resource(Berry::default());
    world.insert_resource(Rng::new(1));
    world.insert_resource(snake(Direction::Right, &[(24, 12), (23, 12)]));
    world.insert_resource(time);
    world.init_resource::<NextState<Phase>>();
    world.init_resource::<Outcome>();
    world.init_resource::<Pulse>();

    world.run_system_once(Snake::crawl).unwrap();

    let berry = world.resource::<Berry>().0;
    let snake = world.resource::<Snake>();

    assert_eq!(
      (
        snake.body.len(),
        snake.body.contains(&berry),
        Pit::GRID.contains(berry),
        berry == Berry::default().0,
      ),
      (3, false, true, false),
    );
  }

  #[test]
  fn initial() {
    assert_eq!(
      Snake::default(),
      snake(Direction::Right, &[(19, 12), (18, 12), (17, 12)]),
    );
  }

  #[test]
  fn draw() {
    let mut world = World::new();

    world.insert_resource(Berry(I16Vec2::ZERO));
    world.insert_resource(snake(Direction::Up, &[(1, 0), (2, 0)]));
    world.init_resource::<Skin>();
    world.spawn(Piece);

    world.run_system_once(Snake::draw).unwrap();

    let mut pieces = world
      .query_filtered::<&Transform, With<Piece>>()
      .iter(&world)
      .map(|transform| (transform.translation, transform.rotation))
      .collect::<Vec<(Vec3, Quat)>>();

    pieces.sort_by(|(a, _), (b, _)| a.x.total_cmp(&b.x));

    assert_eq!(
      pieces,
      [
        (Vec3::new(-152.0, -96.0, 1.0), Quat::IDENTITY),
        (Vec3::new(-144.0, -96.0, 2.0), Quat::IDENTITY),
        (Vec3::new(-136.0, -96.0, 2.0), Quat::IDENTITY),
      ],
    );
  }

  #[test]
  fn draw_spots() {
    let mut world = World::new();

    world.insert_resource(Berry(I16Vec2::new(5, 5)));
    world.insert_resource(snake(Direction::Left, &[(1, 0), (2, 0)]));
    world.init_resource::<Skin>();

    world.run_system_once(Snake::draw).unwrap();

    let mut spots = world
      .query_filtered::<(&Spot, &Transform), With<Piece>>()
      .iter(&world)
      .map(|(spot, transform)| (spot.0, transform.translation.xy()))
      .collect::<Vec<(&str, Vec2)>>();

    spots.sort_by(|a, b| a.0.cmp(b.0));

    assert_eq!(
      spots,
      [
        ("berry", Vec2::new(-112.0, -56.0)),
        ("head", Vec2::new(-144.0, -96.0)),
        ("wall", Vec2::new(-152.0, -96.0)),
      ],
    );
  }

  #[test]
  fn free() {
    assert_eq!(Snake::default().free().len(), 972);
  }

  #[test]
  fn pace_and_score() {
    #[track_caller]
    fn case(length: usize, expected: (u64, u32)) {
      let mut snake = Snake::default();
      snake.body.resize(length, I16Vec2::ZERO);

      assert_eq!(
        (snake.pace(), snake.score()),
        (Duration::from_millis(expected.0), expected.1),
      );
    }

    case(3, (125, 0));
    case(4, (123, 10));
    case(99, (60, 960));
  }

  #[test]
  fn steer() {
    #[track_caller]
    fn case(
      turn: Direction,
      queued: &[Direction],
      paused: bool,
      expected: &[Direction],
      cues: &[Sound],
    ) {
      let mut world = World::new();

      let snake = Snake {
        turns: queued.iter().copied().collect(),
        ..default()
      };

      let mut time = Time::<Virtual>::default();

      if paused {
        time.pause();
      }

      world.insert_resource(Controls {
        turn: Some(turn),
        ..default()
      });

      world.insert_resource(snake);
      world.insert_resource(time);

      world.run_system_once(Snake::steer).unwrap();

      let sounds = world
        .query::<&Sound>()
        .iter(&world)
        .copied()
        .collect::<Vec<Sound>>();

      assert_eq!(world.resource::<Snake>().turns, expected);
      assert_eq!(sounds, cues);
    }

    case(Direction::Up, &[], false, &[Direction::Up], &[Sound::Blip]);
    case(Direction::Up, &[], true, &[], &[]);
    case(Direction::Right, &[], false, &[], &[]);
    case(Direction::Left, &[], false, &[], &[]);

    case(
      Direction::Left,
      &[Direction::Up],
      false,
      &[Direction::Up, Direction::Left],
      &[Sound::Blip],
    );

    case(
      Direction::Down,
      &[Direction::Up],
      false,
      &[Direction::Up],
      &[],
    );

    case(
      Direction::Down,
      &[Direction::Up, Direction::Left],
      false,
      &[Direction::Up, Direction::Left],
      &[],
    );
  }

  #[test]
  fn step() {
    #[track_caller]
    fn case(
      mut actual: Snake,
      turn: Option<Direction>,
      expected: (Step, Snake),
    ) {
      actual.turns.extend(turn);
      assert_eq!((actual.step(I16Vec2::new(5, 5)), actual), expected);
    }

    case(
      snake(Direction::Right, &[(1, 0), (0, 0)]),
      None,
      (Step::Moved, snake(Direction::Right, &[(2, 0), (1, 0)])),
    );

    case(
      snake(Direction::Right, &[(1, 0), (0, 0)]),
      Some(Direction::Up),
      (Step::Moved, snake(Direction::Up, &[(1, 1), (1, 0)])),
    );

    case(
      snake(Direction::Right, &[(4, 5), (3, 5)]),
      None,
      (
        Step::Ate,
        snake(Direction::Right, &[(5, 5), (4, 5), (3, 5)]),
      ),
    );

    case(
      snake(Direction::Left, &[(0, 0), (1, 0)]),
      None,
      (Step::Crashed, snake(Direction::Left, &[(0, 0), (1, 0)])),
    );

    case(
      snake(Direction::Up, &[(0, 24), (0, 23)]),
      None,
      (Step::Crashed, snake(Direction::Up, &[(0, 24), (0, 23)])),
    );

    case(
      snake(Direction::Left, &[(1, 0), (1, 1), (0, 1), (0, 0)]),
      None,
      (
        Step::Moved,
        snake(Direction::Left, &[(0, 0), (1, 0), (1, 1), (0, 1)]),
      ),
    );

    case(
      snake(Direction::Left, &[(1, 0), (1, 1), (0, 1), (0, 0), (0, 2)]),
      None,
      (
        Step::Crashed,
        snake(Direction::Left, &[(1, 0), (1, 1), (0, 1), (0, 0), (0, 2)]),
      ),
    );
  }
}
