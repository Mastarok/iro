pub mod archiver;
pub mod crypto;

pub trait ProgressCallback: Send + Sync {
    fn on_progress(&self, current: u64, total: u64, message: String);
}
