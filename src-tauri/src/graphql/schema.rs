use super::objects::app_config;
use super::types::{AppConfig, AppConfigInput};
use crate::database::DbState;
use async_graphql::{Context, EmptySubscription, Object, Result, Schema};

pub(crate) struct QueryRoot;

#[Object]
impl QueryRoot {
    async fn app_config(&self, ctx: &Context<'_>) -> Result<AppConfig> {
        let db = ctx.data::<DbState>()?;
        let cfg = app_config::get_app_config(&db.0).await?;
        Ok(cfg)
    }
}

pub(crate) struct MutationRoot;

#[Object]
impl MutationRoot {
    async fn update_app_config(
        &self,
        ctx: &Context<'_>,
        input: AppConfigInput,
    ) -> Result<AppConfig> {
        let db = ctx.data::<DbState>()?;
        let cfg = app_config::update_app_config(&db.0, input).await?;
        Ok(cfg)
    }
}

pub(crate) type AppSchema = Schema<QueryRoot, MutationRoot, EmptySubscription>;

fn build_schema() -> AppSchema {
    Schema::build(QueryRoot, MutationRoot, EmptySubscription).finish()
}

#[derive(Clone)]
pub(crate) struct SchemaState(pub(crate) AppSchema);

pub(crate) fn get_schema() -> SchemaState {
    SchemaState(build_schema())
}

pub fn export_schema_sdl() -> String {
    let schema = build_schema();
    schema.sdl()
}
