//! One ordered event per explicit local authoring or execution observation.
//! Reading an event never restores the right to act.
use serde_json::Value;
use std::io;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stream {
    Revision,
    Disposition,
    Attempt,
    Context,
    Inquiry,
}

pub trait History {
    /// A successful return supplies the committed, one-based global sequence.
    fn append(&self, stream: Stream, event: &Value) -> io::Result<u64>;
    /// Retrieve records in commitment order without mixing event domains.
    fn read(&self, stream: Stream) -> io::Result<Vec<(u64, Value)>>;
}
