use rocket::{
    http::Status,
    request::{FromRequest, Outcome},
    response::status::BadRequest,
};
use serde::{Deserialize, Serialize};

use crate::auth::crypto::validate_jwt;

const BEARER: &str = "Bearer ";
const AUTHORIZATION: &str = "Authorization";

#[derive(Serialize, Deserialize, Debug)]
pub(crate) struct Auth {
    pub(crate) user_id: i32,
}
#[derive(Serialize, Deserialize, Debug)]
pub(crate) struct AuthOptional {
    pub(crate) user_id: Option<i32>,
}

#[derive(Debug, PartialEq)]
pub(crate) enum AuthenticationError {
    Missing,
    Invalid,
}

#[cfg(not(tarpaulin_include))] // integration
#[rocket::async_trait]
impl<'r> FromRequest<'r> for Auth {
    type Error = AuthenticationError;
    #[cfg(not(test))]
    async fn from_request(request: &'r rocket::Request<'_>) -> Outcome<Self, Self::Error> {
        match request.headers().get_one(AUTHORIZATION) {
            None => Outcome::Error((Status::Unauthorized, AuthenticationError::Missing)),
            Some(header) => match validate_jwt(token_from_authorization(header)) {
                Err(_) => Outcome::Error((Status::Forbidden, AuthenticationError::Invalid)),
                Ok(user_id) => Outcome::Success(Auth { user_id: user_id }),
            },
        }
    }

    #[cfg(test)]
    async fn from_request(request: &'r rocket::Request<'_>) -> Outcome<Self, Self::Error> {
        Outcome::Success(Auth { user_id: 0 })
    }
}

#[cfg(not(tarpaulin_include))] // integration
#[rocket::async_trait]
impl<'r> FromRequest<'r> for AuthOptional {
    type Error = BadRequest<&'static str>;
    async fn from_request(request: &'r rocket::Request<'_>) -> Outcome<Self, Self::Error> {
        match request.headers().get_one(AUTHORIZATION) {
            None => Outcome::Success(AuthOptional { user_id: None }),
            Some(header) => match validate_jwt(token_from_authorization(header)) {
                Err(e) => Outcome::Error((Status::Forbidden, e)),
                Ok(user_id) => Outcome::Success(AuthOptional {
                    user_id: Some(user_id),
                }),
            },
        }
    }
}

fn token_from_authorization(header: &str) -> &str {
    let token = header.strip_prefix(BEARER).map(str::trim);

    if token.is_none() {
        return "";
    }

    token.unwrap()
}

#[cfg(test)]
mod tests {
    use crate::auth::request::token_from_authorization;

    #[test]
    fn test_happy_header() {
        assert_eq!(
            token_from_authorization("Bearer HEADERCONTENT"),
            "HEADERCONTENT"
        );
    }

    #[test]
    fn test_empty_header() {
        assert_eq!(token_from_authorization("Bearer "), "");
        assert_eq!(token_from_authorization(""), "");
    }

    #[test]
    fn test_invalid_header() {
        assert_eq!(token_from_authorization("Baeren "), "");
    }
}
