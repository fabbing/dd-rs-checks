pub use crate::{event, event_platform, histogram, log, metric, service_check};

pub mod console;
pub mod cshlib;
pub mod rust_check;

// TODO Can we take Metric/ServiceCheck/... as ref to avoid alloc?
// TODO Should Sink provide the configuration, to avoid copy?
pub trait Sink: Sync {
    fn submit_metric(&self, metric: metric::Metric, flush_first: bool); // flush arg really usefull?
    fn submit_service_check(&self, service_check: service_check::ServiceCheck);
    fn submit_event(&self, event: event::Event);
    fn submit_histogram(&self, histogram: histogram::Histrogram, flush_first: bool);
    fn submit_event_platform_event(&self, event: event_platform::Event);

    // FIXME Accept any kind of string
    fn log(&self, level: log::Level, message: String);
}
