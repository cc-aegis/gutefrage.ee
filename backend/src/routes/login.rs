use crate::auth::crypto::{generate_jwt, hash_password};
use crate::entities::prelude::User;
use crate::entities::user;
use rocket::response::status::BadRequest;
use rocket::serde::json::Json;
use rocket::{State, post};
use sea_orm::ColumnTrait;
use sea_orm::{DatabaseConnection, EntityTrait, QueryFilter};
use serde::{Deserialize, Serialize};

const RESPONSE_MISSING_NICKNAME: &str = "missing-nickname";
const RESPONSE_MISSING_PASSWORD: &str = "missing-password";

const RESPONSE_USER_DOES_NOT_EXIST: &str = "user-does-not-exist";
const RESPONSE_INCORRECT_PASSWORD: &str = "incorrect-password";

#[allow(private_interfaces)]
#[post("/login", data = "<input>")]
pub async fn login(
    db: &State<DatabaseConnection>,
    input: Json<LoginBody>,
) -> Result<String, BadRequest<&'static str>> {
    let LoginBody { nickname, password } = input.into_inner();

    let nickname = nickname.trim();
    let password = password.trim();

    if nickname.is_empty() {
        return Err(BadRequest(RESPONSE_MISSING_NICKNAME));
    }

    if password.is_empty() {
        return Err(BadRequest(RESPONSE_MISSING_PASSWORD));
    }

    let user = User::find()
        .filter(user::Column::Nickname.eq(nickname))
        .one(&**db)
        .await
        .unwrap()
        .ok_or(BadRequest(RESPONSE_USER_DOES_NOT_EXIST))?;

    if hash_password(&password, &user.salt) != user.password_hash {
        return Err(BadRequest(RESPONSE_INCORRECT_PASSWORD));
    }

    let token = generate_jwt(user.id);

    Ok(token)
}

#[derive(Serialize, Deserialize)]
struct LoginBody {
    nickname: String,
    password: String,
}

#[cfg(test)]
mod tests {
    use crate::auth::crypto::{gen_u128_identifier, hash_password};
    use crate::entities::user;
    use crate::minio::Minio;
    use crate::routes::login::{LoginBody, login};
    use crate::setup::set_up_mock_client;
    use minio::s3::utils::sha256_hash;
    use rocket::http::Status;
    use rocket::local::blocking::LocalResponse;
    use rocket::serde::json::serde_json;
    use rocket::{routes, uri};
    use sea_orm::{DatabaseBackend, MockDatabase};

    fn run_login_case(
        login_body: LoginBody,
        query_result: user::Model,
        assertion: fn(LocalResponse),
    ) {
        let salt = gen_u128_identifier();
        let password_hash = hash_password("password", &salt);

        let db =
            MockDatabase::new(DatabaseBackend::Postgres).append_query_results([vec![query_result]]);

        let (client, db) = set_up_mock_client(db, Minio::mock(), routes![login]);
        let response = client
            .post(uri!(super::login))
            .body(serde_json::to_string(&login_body).unwrap())
            .dispatch();

        assertion(response);
    }

    #[test]
    fn test_login_correct() {
        let login_body = LoginBody {
            nickname: String::from("nickname"),
            password: String::from("password"),
        };

        let salt = gen_u128_identifier();
        let password_hash = hash_password("password", &salt);

        run_login_case(
            login_body,
            user::Model {
                id: 0,
                nickname: String::from("nickname"),
                password_hash,
                salt,
            },
            |response| assert_eq!(response.status(), Status::Ok),
        );
    }

    #[test]
    fn test_login_incorrect_password() {
        let login_body = LoginBody {
            nickname: String::from("nickname"),
            password: String::from("6Bä°2r%p"),
        };

        let salt = gen_u128_identifier();
        let password_hash = hash_password("password", &salt);

        run_login_case(
            login_body,
            user::Model {
                id: 0,
                nickname: String::from("nickname"),
                password_hash,
                salt,
            },
            |response| {
                assert_eq!(response.status(), Status::BadRequest);
            },
        );
    }

    #[test]
    fn test_login_incorrect_salt() {
        let login_body = LoginBody {
            nickname: String::from("nickname"),
            password: String::from("password"),
        };

        let salt = gen_u128_identifier();
        let password_hash = hash_password("password", &salt);

        run_login_case(
            login_body,
            user::Model {
                id: 0,
                nickname: String::from("nickname"),
                password_hash,
                salt: sha256_hash(salt.as_bytes()),
            },
            |response| {
                assert_eq!(response.status(), Status::BadRequest);
            },
        );
    }
}
