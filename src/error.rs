use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub enum Error {
  #[snafu(display("unknown game `{slug}`"))]
  UnknownGame { slug: String },
}
