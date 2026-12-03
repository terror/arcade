use super::*;

#[derive(Component)]
#[require(Sprite)]
pub(crate) struct Tier(pub(crate) u8);
