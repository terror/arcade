use super::*;

#[derive(Component)]
pub(crate) struct Tally(pub(crate) Side);

impl Tally {
  pub(crate) fn sync(
    score: Res<Score>,
    mut status: ResMut<Status>,
    mut tallies: Query<(&Tally, &mut Label)>,
  ) {
    status.set("player", score.left);
    status.set("cpu", score.right);
    status.set("edges", score.edges);
    status.set("returns", score.returns);
    status.set("score", score.left);

    for (tally, mut label) in &mut tallies {
      label.text = score.get(tally.0).to_string();
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn sync() {
    let mut world = World::new();

    world.insert_resource(Score {
      edges: 3,
      left: 1,
      returns: 4,
      right: 2,
    });
    world.init_resource::<Status>();

    let tally = world
      .spawn((Tally(Side::Right), Label::new("foo", Ink::Bone, 1)))
      .id();

    world.run_system_once(Tally::sync).unwrap();

    let status = world.resource::<Status>();

    assert_eq!(
      (
        world.get::<Label>(tally).unwrap().text.as_str(),
        ["player", "cpu", "edges", "returns"].map(|key| status.get(key)),
      ),
      ("2", [Some("1"), Some("2"), Some("3"), Some("4")]),
    );
  }
}
