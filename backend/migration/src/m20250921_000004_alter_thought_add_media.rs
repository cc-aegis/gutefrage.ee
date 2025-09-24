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
                    .add_column(
                        ColumnDef::new(Alias::new("media_ids"))
                            .array(ColumnType::String(Default::default()))
                            .not_null()
                            .default(SimpleExpr::Value(Value::Array(
                                ArrayType::String,
                                Some(Box::new(Vec::new())),
                            ))),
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
                    .drop_column(Alias::new("media_ids"))
                    .to_owned(),
            )
            .await
    }
}

#[derive(Iden)]
enum Thought {
    Table,
}
