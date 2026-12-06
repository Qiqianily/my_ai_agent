use std::sync::OnceLock;

use tokio::sync::Semaphore;

static SEMAPHORE: OnceLock<Semaphore> = OnceLock::new();

/// Returns a shared semaphore instance, creating it if necessary.
///
/// The semaphore is initialized with a capacity of 3 permits.
pub fn get_semaphore() -> &'static Semaphore {
    SEMAPHORE.get_or_init(|| Semaphore::new(3))
}
