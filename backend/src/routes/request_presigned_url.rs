use crate::setup::Minio;
use http::Method;
use rand::Rng;
use rocket::{State, get};

fn gen_u128_identifier() -> String {
    format!("{:X}", rand::rng().random::<u128>())
}

#[get("/request_presigned_url")]
pub async fn request_presigned_url(minio: &State<Minio>) -> String {
    minio
        .client
        .get_presigned_object_url(minio.bucket.clone(), gen_u128_identifier(), Method::GET)
        .send()
        .await
        .unwrap()
        .url
}
