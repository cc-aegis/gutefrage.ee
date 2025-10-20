use crate::auth::crypto::gen_u128_identifier;
use crate::minio::Minio;
use http::Method;
use rocket::{State, get, serde::json::Json};
use serde::Serialize;

#[derive(Serialize)]
struct RequestResult {
    url: String,
    id: String,
}

#[cfg(not(tarpaulin_include))]
#[allow(private_interfaces)]
#[get("/request_presigned_url")]
pub async fn request_presigned_url(minio: &State<Minio>) -> Json<RequestResult> {
    let id = gen_u128_identifier();
    let url = minio
        .generate_presigned_object_url(&id, Method::PUT)
        .await
        .unwrap();

    Json(RequestResult { url, id })
}
