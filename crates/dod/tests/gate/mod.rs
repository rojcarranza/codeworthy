//! The whole gate on a sample.

use crate::common::{Run, Sample, run};

/// The whole gate, where `Sample::check` asks for its first stage alone.
pub fn gate(sample: &Sample) -> Run {
    run(&sample.root, &["check"], &[])
}
