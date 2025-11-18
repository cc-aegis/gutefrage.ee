use crate::entities::prelude::{Thought, User};
use crate::prometheus::METRIC_RETENTION;
use crate::prometheus::metrics::PrometheusMetrics;
use rocket::{State, get};
use sea_orm::{DatabaseConnection, EntityTrait, PaginatorTrait};

#[allow(private_interfaces)]
#[get("/metrics")]
pub async fn metrics(db: &State<DatabaseConnection>, metrics: &State<PrometheusMetrics>) -> String {
    let thought_count = Thought::find().count(&**db).await.unwrap();
    let user_count = User::find().count(&**db).await.unwrap();
    let average_latency_seconds = metrics.inner().average_latency_seconds().unwrap_or(0.0);
    let total_recent_traffic = metrics.inner().recent_traffic();
    let total_recent_errors = metrics.inner().recent_errors();

    format!(
        "gutefrage_thought_count {thought_count}
gutefrage_user_count {user_count}
# HELP gutefrage_average_latency_seconds derived from last {0:.1} minutes of data.
gutefrage_average_latency_seconds {average_latency_seconds}
# HELP gutefrage_total_recent_traffic derived from last {0:.1} minutes of data.
gutefrage_total_recent_traffic[{1}m] {total_recent_traffic}
# HELP gutefrage_total_recent_errors derived from last {0:.1} minutes of data.
gutefrage_total_recent_errors[{1}m] {total_recent_errors}",
        METRIC_RETENTION.as_secs_f32() / 60.0,
        (METRIC_RETENTION.as_secs_f32() / 60.0).round() as usize,
    )
}
