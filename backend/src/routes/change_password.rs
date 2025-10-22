#[cfg(not(test))]
use crate::auth::crypto::gen_u128_identifier;
use crate::auth::crypto::{hash_password, verify_password_rules};
use crate::auth::request::Auth;
use crate::entities::prelude::User;
use rocket::response::status::BadRequest;
use rocket::serde::json::Json;
use rocket::{State, post};
use sea_orm::{ActiveModelTrait, DatabaseConnection, EntityTrait, IntoActiveModel, Set};
use serde::{Deserialize, Serialize};

const RESPONSE_INCORRECT_PASSWORD: &str = "incorrect-password";
const RESPONSE_MISSING_PASSWORD: &str = "missing-password";

#[cfg(test)]
pub fn gen_u128_identifier() -> String {
    String::from("1234567890abcdef1234567890abcdef")
}

#[allow(private_interfaces)]
#[post("/change-password", data = "<input>")]
pub async fn change_password(
    db: &State<DatabaseConnection>,
    input: Json<PasswordChangeRequest>,
    auth: Auth,
) -> Result<(), BadRequest<&'static str>> {
    let PasswordChangeRequest {
        current_password,
        updated_password,
    } = input.into_inner();

    if current_password.is_empty() || updated_password.is_empty() {
        return Err(BadRequest(RESPONSE_MISSING_PASSWORD));
    }

    verify_password_rules(&updated_password)?;

    let user = User::find_by_id(auth.user_id)
        .one(&**db)
        .await
        .unwrap()
        .unwrap();

    if hash_password(&current_password, &user.salt) != user.password_hash {
        return Err(BadRequest(RESPONSE_INCORRECT_PASSWORD));
    }

    let mut user = user.into_active_model();

    let salt = gen_u128_identifier();
    let password_hash = hash_password(&updated_password, &salt);

    user.salt = Set(salt);
    user.password_hash = Set(password_hash);
    user.update(&**db).await.unwrap();

    Ok(())
}

#[derive(Serialize, Deserialize)]
struct PasswordChangeRequest {
    current_password: String,
    updated_password: String,
}

#[cfg(test)]
mod tests {
    use crate::auth::crypto::{gen_u128_identifier, hash_password};
    use crate::entities::user;
    use crate::minio::Minio;
    use crate::routes::change_password::{PasswordChangeRequest, change_password};
    use crate::setup::set_up_mock_client;
    use rocket::serde::json::serde_json;
    use rocket::{routes, uri};
    use sea_orm::Value::{BigUnsigned, String as VString};
    use sea_orm::{DatabaseBackend, MockDatabase, MockExecResult, Transaction};

    #[test]
    fn test_change_password() {
        let salt = gen_u128_identifier();
        let db = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([vec![user::Model {
                id: 0,
                nickname: String::from("Hans Werner"),
                password_hash: hash_password("b4dpassw@rd", &salt),
                salt,
            }]])
            .append_exec_results([MockExecResult {
                last_insert_id: 42,
                rows_affected: 1,
            }]);
        let (client, db) = set_up_mock_client(db, Minio::mock(), routes![change_password]);
        let response = client
            .post(uri!(super::change_password))
            .body(
                serde_json::to_string(&PasswordChangeRequest {
                    current_password: String::from("b4dpassw@rd"),
                    updated_password: String::from("342C]lC8DVzscI&-"),
                })
                .unwrap(),
            )
            .dispatch();

        assert_eq!(
            db.into_transaction_log(),
            [
                Transaction::from_sql_and_values(
                    DatabaseBackend::Postgres,
                    "SELECT \"user\".\"id\", \"user\".\"nickname\", \"user\".\"password_hash\", \"user\".\"salt\" FROM \"user\" WHERE \"user\".\"id\" = $1 LIMIT $2",
                    [0.into(), BigUnsigned(Some(1))],
                ),
                Transaction::from_sql_and_values(
                    DatabaseBackend::Postgres,
                    "UPDATE \"user\" SET \"password_hash\" = $1, \"salt\" = $2 WHERE \"user\".\"id\" = $3 RETURNING \"id\", \"nickname\", \"password_hash\", \"salt\"",
                    [
                        VString(Some(Box::new(hash_password(
                            "342C]lC8DVzscI&-",
                            "1234567890abcdef1234567890abcdef"
                        )))),
                        VString(Some(Box::new(
                            "1234567890abcdef1234567890abcdef".to_string()
                        ))),
                        0.into()
                    ]
                )
            ]
        );
    }
}
