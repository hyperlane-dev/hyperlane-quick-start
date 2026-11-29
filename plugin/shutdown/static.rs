use super::*;

/// Global static storage for the shutdown hook handler, initialized once.
pub(super) static SHUTDOWN: OnceLock<Arc<dyn FutureFn<()>>> = OnceLock::new();
