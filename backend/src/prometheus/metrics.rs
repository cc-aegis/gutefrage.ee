use crate::prometheus::METRIC_RETENTION;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Clone)]
pub struct PrometheusMetrics {
    response_history: Arc<Mutex<VecDeque<PrometheusEntry>>>,
}

pub struct PrometheusEntry {
    pub time: Instant,
    pub latency: Duration,
    pub error: bool,
}

impl PrometheusMetrics {
    pub fn new() -> Self {
        PrometheusMetrics {
            response_history: Arc::new(Mutex::new(VecDeque::new())),
        }
    }

    fn drop_old_entries(&self) {
        let now = Instant::now();
        let mut history = self.response_history.lock().unwrap();
        while history
            .front()
            .is_some_and(|entry| now - entry.time > METRIC_RETENTION)
        {
            history.pop_front();
        }
    }

    pub fn record(&self, entry: PrometheusEntry) {
        self.drop_old_entries();
        self.response_history.lock().unwrap().push_back(entry);
    }

    pub fn average_latency_seconds(&self) -> Option<f32> {
        self.drop_old_entries();
        let history = self.response_history.lock().unwrap();
        let sum = history.iter().map(|entry| entry.latency).sum::<Duration>();
        match history.len() {
            0 => None,
            len => Some(sum.as_secs_f32() / len as f32),
        }
    }

    pub fn recent_traffic(&self) -> usize {
        self.drop_old_entries();
        self.response_history.lock().unwrap().len()
    }

    pub fn recent_errors(&self) -> usize {
        self.drop_old_entries();
        self.response_history
            .lock()
            .unwrap()
            .iter()
            .filter(|entry| entry.error)
            .count()
    }
}
