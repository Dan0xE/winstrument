mod callback;
use callback::set_instrumentation_callback;

mod error;
use error::Result;

pub mod windows;
pub use callback::InstrumentationCallback;

pub fn init(callback: InstrumentationCallback) -> Result<()> {
    set_instrumentation_callback(Some(callback))
}

pub fn free() -> Result<()> {
    set_instrumentation_callback(None)
}
