use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
use minio::s3::utils::sha256_hash;
use rand::Rng;
use rocket::response::status::BadRequest;
use rocket::serde::{Deserialize, Serialize};
#[cfg(not(test))]
use std::env;
#[cfg(not(test))]
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn gen_u128_identifier() -> String {
    format!("{:0>32x}", rand::rng().random::<u128>())
}

pub fn hash_password(password: &str, salt: &str) -> String {
    sha256_hash(format!("{password}{salt}").as_bytes())
}

#[derive(Debug, Deserialize, Serialize, Clone)]
struct UserClaims {
    user_id: i32,
    exp: u128,
}

const JWT_EXPIRATION_TIME_NANOSECONDS: u128 = 86_400_000_000_000;

const RESPONSE_INVALID_TOKEN: &str = "invalid-token";
const RESPONSE_EXPIRED_TOKEN: &str = "expired-token";

#[cfg(not(test))]
fn get_jwt_secret() -> &'static [u8] {
    static JWT_SECRET: OnceLock<&'static [u8]> = OnceLock::new();
    JWT_SECRET.get_or_init(|| {
        dotenv::dotenv().ok();
        env::var("JWT_SECRET").unwrap().leak().as_bytes()
    })
}

#[cfg(test)]
fn get_jwt_secret() -> &'static [u8] {
    b"secret"
}

pub fn generate_jwt(user_id: i32) -> String {
    let user_claim = UserClaims {
        user_id,
        exp: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
            + JWT_EXPIRATION_TIME_NANOSECONDS,
    };

    let encoded = encode(
        &Header::default(),
        &user_claim,
        &EncodingKey::from_secret(get_jwt_secret()),
    );

    encoded.unwrap()
}

pub fn validate_jwt(jwt: &str) -> Result<i32, BadRequest<&'static str>> {
    let decoded = decode::<UserClaims>(
        jwt,
        &DecodingKey::from_secret(get_jwt_secret()),
        &Validation::default(),
    );

    let UserClaims { user_id, exp } = decoded
        .map_err(|_| BadRequest(RESPONSE_INVALID_TOKEN))?
        .claims;

    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();

    if exp > now {
        Ok(user_id)
    } else {
        Err(BadRequest(RESPONSE_EXPIRED_TOKEN))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gen_u128_identifier_len() {
        assert_eq!(gen_u128_identifier().len(), 32);
    }

    #[test]
    fn test_hash_password_uses_salt() {
        assert_eq!(
            hash_password("password", "salt"),
            hash_password("password", "salt")
        );
        assert_ne!(
            hash_password("password", "salt"),
            hash_password("password", "other salt")
        );
    }

    #[test]
    fn test_jwt_does_not_repeat() {
        assert_ne!(generate_jwt(0), generate_jwt(0));
    }

    #[test]
    fn test_jwt_is_decodable() {
        for user_id in 0..20 {
            assert_eq!(validate_jwt(&generate_jwt(user_id)), Ok(user_id));
        }
    }

    #[test]
    fn test_invalid_jwt_token() {
        assert_eq!(validate_jwt(""), Err(BadRequest(RESPONSE_INVALID_TOKEN)));
    }
}
