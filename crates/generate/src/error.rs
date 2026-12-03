use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub(crate) enum Error {
  #[snafu(display("failed to draw cover for `{slug}`"))]
  Cover {
    slug: &'static str,
    source: engine::Error,
  },
  #[snafu(display("failed to encode `{}`", path.display()))]
  Encode {
    path: PathBuf,
    source: png::EncodingError,
  },
  #[snafu(display("I/O error at `{}`", path.display()))]
  Io { path: PathBuf, source: io::Error },
  #[snafu(display("failed to serialize catalog"))]
  Serialize { source: serde_json::Error },
}
