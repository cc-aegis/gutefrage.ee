use std::time::Duration;

pub mod fairings;
pub mod metrics;

pub const METRIC_RETENTION: Duration = Duration::from_mins(5);
