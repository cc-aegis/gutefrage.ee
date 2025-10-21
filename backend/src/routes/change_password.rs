use crate::auth::crypto::{gen_u128_identifier, hash_password, verify_password_rules};
use crate::auth::request::Auth;
use crate::entities::prelude::User;
use rocket::response::status::BadRequest;
use rocket::serde::json::Json;
use rocket::{State, post};
use sea_orm::{ActiveModelTrait, DatabaseConnection, EntityTrait, IntoActiveModel, Set};
use serde::Deserialize;

const RESPONSE_INCORRECT_PASSWORD: &str = "incorrect-password";
const RESPONSE_MISSING_PASSWORD: &str = "missing-password";

#[cfg(not(tarpaulin_include))]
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

#[derive(Deserialize)]
struct PasswordChangeRequest {
    current_password: String,
    updated_password: String,
}
