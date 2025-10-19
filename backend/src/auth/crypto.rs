use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
use minio::s3::utils::sha256_hash;
use rand::Rng;
use rocket::response::status::BadRequest;
use rocket::serde::{Deserialize, Serialize};
#[cfg(not(test))]
use std::env;
use std::ops::RangeInclusive;
#[cfg(not(test))]
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn gen_u128_identifier() -> String {
    format!("{:0>32x}", rand::rng().random::<u128>())
}

pub fn hash_password(password: &str, salt: &str) -> String {
    sha256_hash(format!("{password}{salt}").as_bytes())
}

const RESPONSE_PASSWORD_TOO_SHORT: &str = "password-too-short";
const RESPONSE_PASSWORD_MUST_CONTAIN_NUMBER: &str = "password-must-contain-number";
const RESPONSE_PASSWORD_MUST_CONTAIN_SPECIAL_CHARACTER: &str =
    "password-must-contain-special-character";
const RESPONSE_PASSWORD_CONTAINS_WHITESPACE: &str = "password-contains-whitespace";
const RESPONSE_NICKNAME_TOO_SHORT: &str = "nickname-too-short";
const RESPONSE_NICKNAME_TOO_LONG: &str = "nickname-too-long";

const MINIMUM_PASSWORD_LENGTH: usize = 8;
const ACCEPTED_NICKNAME_LENGTH: RangeInclusive<usize> = 3..=40;

pub fn verify_nickname_rules(nickname: &str) -> Result<(), BadRequest<&'static str>> {
    if nickname.len() < *ACCEPTED_NICKNAME_LENGTH.start() {
        Err(BadRequest(RESPONSE_NICKNAME_TOO_SHORT))
    } else if nickname.len() > *ACCEPTED_NICKNAME_LENGTH.end() {
        Err(BadRequest(RESPONSE_NICKNAME_TOO_LONG))
    } else {
        Ok(())
    }
}

pub fn verify_password_rules(password: &str) -> Result<(), BadRequest<&'static str>> {
    if password.len() < MINIMUM_PASSWORD_LENGTH {
        Err(BadRequest(RESPONSE_PASSWORD_TOO_SHORT))
    } else if !password.chars().any(|c| c.is_numeric()) {
        Err(BadRequest(RESPONSE_PASSWORD_MUST_CONTAIN_NUMBER))
    } else if password.chars().all(|c| c.is_alphanumeric()) {
        Err(BadRequest(RESPONSE_PASSWORD_MUST_CONTAIN_SPECIAL_CHARACTER))
    } else if password.chars().any(|c| c.is_whitespace()) {
        Err(BadRequest(RESPONSE_PASSWORD_CONTAINS_WHITESPACE))
    } else {
        Ok(())
    }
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
    fn test_verify_nickname_rules() {
        assert_eq!(
            verify_nickname_rules(""),
            Err(BadRequest(RESPONSE_NICKNAME_TOO_SHORT))
        );
        assert_eq!(
            verify_nickname_rules("a"),
            Err(BadRequest(RESPONSE_NICKNAME_TOO_SHORT))
        );
        assert_eq!(
            verify_nickname_rules("ab"),
            Err(BadRequest(RESPONSE_NICKNAME_TOO_SHORT))
        );
        assert_eq!(verify_nickname_rules("abc"), Ok(()));
        assert_eq!(
            verify_nickname_rules("1234567890123456789012345678901234567890"),
            Ok(())
        );
        assert_eq!(
            verify_nickname_rules("12345678901234567890123456789012345678901"),
            Err(BadRequest(RESPONSE_NICKNAME_TOO_LONG))
        );
    }

    #[test]
    fn test_verify_password_rules() {
        assert_eq!(
            verify_password_rules(""),
            Err(BadRequest(RESPONSE_PASSWORD_TOO_SHORT))
        );
        assert_eq!(
            verify_password_rules("1234567"),
            Err(BadRequest(RESPONSE_PASSWORD_TOO_SHORT))
        );
        assert_eq!(
            verify_password_rules("password"),
            Err(BadRequest(RESPONSE_PASSWORD_MUST_CONTAIN_NUMBER))
        );
        assert_eq!(
            verify_password_rules("password123"),
            Err(BadRequest(RESPONSE_PASSWORD_MUST_CONTAIN_SPECIAL_CHARACTER))
        );
        assert_eq!(
            verify_password_rules(" p4ssw@rd"),
            Err(BadRequest(RESPONSE_PASSWORD_CONTAINS_WHITESPACE))
        );
        assert_eq!(
            verify_password_rules("contains 2 spaces!"),
            Err(BadRequest(RESPONSE_PASSWORD_CONTAINS_WHITESPACE))
        );
        assert_eq!(
            verify_password_rules("pw w/\tt4b"),
            Err(BadRequest(RESPONSE_PASSWORD_CONTAINS_WHITESPACE))
        );
        assert_eq!(verify_password_rules("v4l1dpw!"), Ok(()));
        assert_eq!(verify_password_rules("kFxXx%@#7&5&Z!4F6gRu"), Ok(()));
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
