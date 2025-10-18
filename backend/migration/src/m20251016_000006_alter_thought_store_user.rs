use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .alter_table(
                Table::alter()
                    .table(Thought::Table)
                    .drop_column(Alias::new("nickname"))
                    .add_column(
                        ColumnDef::new(Alias::new("user_id"))
                            .integer()
                            .not_null(),
                    )
                    .add_column(
                        ColumnDef::new(Alias::new("is_anonymous"))
                            .boolean()
                            .not_null(),
                    )
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .alter_table(
                Table::alter()
                    .table(Thought::Table)
                    .drop_column(Alias::new("user_id"))
                    .drop_column(Alias::new("is_anonymous"))
                    .add_column(
                        ColumnDef::new(Alias::new("nickname"))
                            .string(),
                    )
                    .to_owned(),
            )
            .await
    }
}

#[derive(Iden)]
enum Thought {
    Table,
}
