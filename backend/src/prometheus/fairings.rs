use crate::prometheus::metrics::{PrometheusEntry, PrometheusMetrics};
use rocket::fairing::{Fairing, Info, Kind};
use rocket::{Data, Request, Response};
use std::time::Instant;

pub struct PrometheusFairing;

#[rocket::async_trait]
impl Fairing for PrometheusFairing {
    fn info(&self) -> Info {
        Info {
            name: "Gather Prometheus Metrics",
            kind: Kind::Request | Kind::Response,
        }
    }

    async fn on_request(&self, request: &mut Request<'_>, _: &mut Data<'_>) {
        request.local_cache(|| Some(Instant::now()));
    }

    async fn on_response<'r>(&self, request: &'r Request<'_>, response: &mut Response<'r>) {
        let time = Instant::now();
        let latency = time - request.local_cache(|| None::<Instant>).unwrap();
        let error = (500..600).contains(&response.status().code);

        if let Some(metrics) = request.rocket().state::<PrometheusMetrics>() {
            metrics.record(PrometheusEntry {
                time,
                latency,
                error,
            })
        }
    }
}
