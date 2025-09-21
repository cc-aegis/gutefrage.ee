use crate::setup::Minio;
use http::Method;
use rand::Rng;
use rocket::{State, get, serde::json::Json};
use serde::Serialize;

fn gen_u128_identifier() -> String {
    format!("{:x}", rand::rng().random::<u128>())
}

#[derive(Serialize)]
struct RequestResult {
    url: String,
    id: String,
}

#[allow(private_interfaces)]
#[get("/request_presigned_url")]
pub async fn request_presigned_url(minio: &State<Minio>) -> Json<RequestResult> {
    let id = gen_u128_identifier();
    let url = minio
        .client
        .get_presigned_object_url(minio.bucket.clone(), &id, Method::PUT)
        .send()
        .await
        .unwrap()
        .url;
    Json(RequestResult { url, id })
}
