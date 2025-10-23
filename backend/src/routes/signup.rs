#[cfg(not(test))]
use crate::auth::crypto::gen_u128_identifier;
use crate::auth::crypto::{
    generate_jwt, hash_password, verify_nickname_rules, verify_password_rules,
};
use crate::entities::prelude::User;
use crate::entities::user;
use rocket::response::status::BadRequest;
use rocket::serde::json::Json;
use rocket::{State, post};
use sanitize_html::rules::Rules;
use sanitize_html::sanitize_str;
use sea_orm::{ActiveValue, DatabaseConnection, EntityTrait};
use serde::{Deserialize, Serialize};

const RESPONSE_NICKNAME_ALREADY_TAKEN: &str = "nickname-already-taken";
const RESPONSE_INVALID_NICKNAME: &str = "invalid-nickname";

#[cfg(test)]
fn gen_u128_identifier() -> String {
    String::from("1234567890abcdef1234567890abcdef")
}

#[allow(private_interfaces)]
#[post("/signup", data = "<input>")]
pub async fn signup(
    db: &State<DatabaseConnection>,
    input: Json<SignupBody>,
) -> Result<String, BadRequest<&'static str>> {
    let SignupBody { nickname, password } = input.into_inner();

    let nickname = nickname.trim().to_string();

    let sanitized = sanitize_str(&Rules::default(), &nickname).unwrap();

    if sanitized != nickname {
        return Err(BadRequest(RESPONSE_INVALID_NICKNAME));
    }

    verify_nickname_rules(&nickname)?;
    verify_password_rules(&password)?;

    let salt = gen_u128_identifier();

    let password_hash = hash_password(&password, &salt);

    let new_user = user::ActiveModel {
        id: Default::default(),
        nickname: ActiveValue::Set(nickname),
        password_hash: ActiveValue::Set(password_hash),
        salt: ActiveValue::Set(salt),
    };

    let user_id = User::insert(new_user)
        .exec(&**db)
        .await
        .map_err(|_| BadRequest(RESPONSE_NICKNAME_ALREADY_TAKEN))?
        .last_insert_id;

    Ok(generate_jwt(user_id))
}

#[derive(Serialize, Deserialize)]
struct SignupBody {
    nickname: String,
    password: String,
}

#[cfg(test)]
mod tests {
    use crate::auth::crypto::{gen_u128_identifier, hash_password};
    use crate::minio::Minio;
    use crate::routes::signup::{SignupBody, signup};
    use crate::setup::set_up_mock_client;
    use rocket::serde::json::serde_json;
    use rocket::{routes, uri};
    use sea_orm::Value::String as VString;
    use sea_orm::{DatabaseBackend, MockDatabase, MockExecResult, Transaction};

    #[test]
    fn test_change_password() {
        let salt = gen_u128_identifier();
        let db =
            MockDatabase::new(DatabaseBackend::Postgres).append_exec_results([MockExecResult {
                last_insert_id: 42,
                rows_affected: 1,
            }]);
        let (client, db) = set_up_mock_client(db, Minio::mock(), routes![signup]);
        let response = client
            .post(uri!(super::signup))
            .body(
                serde_json::to_string(&SignupBody {
                    nickname: String::from("user1234"),
                    password: String::from("t5%.Lm1p"),
                })
                .unwrap(),
            )
            .dispatch();

        assert_eq!(
            db.into_transaction_log(),
            [Transaction::from_sql_and_values(
                DatabaseBackend::Postgres,
                "INSERT INTO \"user\" (\"nickname\", \"password_hash\", \"salt\") VALUES ($1, $2, $3) RETURNING \"id\"",
                [
                    VString(Some(Box::new(String::from("user1234")))),
                    VString(Some(Box::new(hash_password(
                        "t5%.Lm1p",
                        "1234567890abcdef1234567890abcdef"
                    )))),
                    VString(Some(Box::new(
                        "1234567890abcdef1234567890abcdef".to_string()
                    ))),
                ]
            )]
        );
    }
}
