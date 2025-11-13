#![allow(unexpected_cfgs)]

pub use sea_orm_migration::prelude::*;

#[cfg(not(tarpaulin_include))]
mod m20250914_000001_create_thought_table;
#[cfg(not(tarpaulin_include))]
mod m20250914_000002_alter_thought_add_timestamp;
#[cfg(not(tarpaulin_include))]
mod m20250919_000003_alter_thought_add_title;
#[cfg(not(tarpaulin_include))]
mod m20250921_000004_alter_thought_add_media;
#[cfg(not(tarpaulin_include))]
mod m20251016_000005_create_user_table;
#[cfg(not(tarpaulin_include))]
mod m20251016_000006_alter_thought_store_user;
#[cfg(not(tarpaulin_include))]
mod m20251019_000007_store_votes_by_user;
#[cfg(not(tarpaulin_include))]
mod m20251019_000008_post_visibility;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    #[cfg(not(tarpaulin_include))]
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20250914_000001_create_thought_table::Migration),
            Box::new(m20250914_000002_alter_thought_add_timestamp::Migration),
            Box::new(m20250919_000003_alter_thought_add_title::Migration),
            Box::new(m20250921_000004_alter_thought_add_media::Migration),
            Box::new(m20251016_000005_create_user_table::Migration),
            Box::new(m20251016_000006_alter_thought_store_user::Migration),
            Box::new(m20251019_000007_store_votes_by_user::Migration),
            Box::new(m20251019_000008_post_visibility::Migration),
        ]
    }
}
