use std::env;
use std::sync::OnceLock;
use chrono::Utc;
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use minio::s3::utils::sha256_hash;
use rand::Rng;
use rocket::response::status::BadRequest;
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
    exp: usize
}

const JWT_EXPIRATION_TIME_SECONDS: i64 = 86400;

const RESPONSE_INVALID_TOKEN: &str = "invalid-token";
const RESPONSE_EXPIRED_TOKEN: &str = "expired-token";

fn get_jwt_secret() -> &'static [u8] {
    static JWT_SECRET: OnceLock<&'static [u8]> = OnceLock::new();
    JWT_SECRET.get_or_init(|| {
        dotenv::dotenv().ok();
        env::var("JWT_SECRET")
            .unwrap()
            .leak()
            .as_bytes()
    })
}

pub fn generate_jwt(user_id: i32) -> String {
    let user_claim = UserClaims {
        user_id,
        exp: Utc::now()
            .checked_add_signed(chrono::Duration::seconds(JWT_EXPIRATION_TIME_SECONDS))
            .expect("Invalid timestamp")
            .timestamp() as usize,
    };

    let encoded = encode(
        &Header::default(),
        &user_claim,
        &EncodingKey::from_secret(get_jwt_secret())
    );

    encoded.unwrap()
}

pub fn validate_jwt(jwt: String) -> Result<i32, BadRequest<&'static str>> {
    let decoded = decode::<UserClaims>(
        &jwt,
        &DecodingKey::from_secret(get_jwt_secret()),
        &Validation::default()
    );

    let UserClaims { user_id, exp } = decoded
        .map_err(|_| BadRequest(RESPONSE_INVALID_TOKEN))?
        .claims;

    if exp > Utc::now().timestamp() as usize {
        Ok(user_id)
    } else {
        Err(BadRequest(RESPONSE_EXPIRED_TOKEN))
    }
}