use minio::s3::utils::sha256_hash;
use rand::Rng;
use rocket::serde::{Deserialize, Serialize};

pub fn gen_u128_identifier() -> String {
    format!("{:x}", rand::rng().random::<u128>())
}

pub fn hash_password(password: &str, salt: &str) -> String {
    sha256_hash(format!("{password}{salt}").as_bytes())
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct UserClaims {
    pub user_id: i32,
    // TODO: make priv and validate in this mod instead
    pub(crate) exp: usize
}

// TODO: generate_jwt(), validate_jwt()