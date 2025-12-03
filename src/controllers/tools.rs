#![allow(clippy::all)]
#![allow(clippy::missing_errors_doc)]
#![allow(clippy::unnecessary_struct_initialization)]
#![allow(clippy::unused_async)]

use axum::{
    debug_handler,
    extract::{Path, State},
    Json,
};
use loco_rs::prelude::*;
use sea_orm::{ActiveModelTrait, EntityTrait, QueryOrder, Set};
use serde::Deserialize;

use crate::models::_entities::tools;

/// JSON body for create/update
#[derive(Deserialize)]
pub struct ToolParams {
    pub check_list: Option<String>,
    pub tool: Option<String>,
    pub hits_pm: Option<String>,
    pub hits_since_pm: Option<String>,
    pub description: Option<String>,
    pub verified: Option<String>,
    pub location_run: Option<String>,
    pub location_storage: Option<String>,
    pub size_left2right: Option<String>,
    pub size_front2back: Option<String>,
    pub size_shut_height: Option<String>,
    pub workcenter_primary: Option<String>,
    pub workcenter_secondary: Option<String>,
    pub weight_top: Option<String>,
    pub weight_total: Option<String>,
    pub status: Option<String>,
    pub time_setup: Option<String>,
    pub manufacturer: Option<String>,
    pub operation_number: Option<String>,
    pub asset_number: Option<String>,
    pub job_number: Option<String>,
    pub owner: Option<String>,
    pub tonnage: Option<String>,
    pub spm: Option<String>,
    pub material_width: Option<String>,
    pub feed_pitch: Option<String>,
    pub tool_customer: Option<String>,
    pub notes: Option<String>,
}

impl ToolParams {
    fn apply_to_active(self, active: &mut tools::ActiveModel) {
        macro_rules! set_if {
            ($field:ident) => {
                if let Some(v) = self.$field {
                    active.$field = Set(Some(v));
                }
            };
        }

        set_if!(check_list);
        set_if!(tool);
        set_if!(hits_pm);
        set_if!(hits_since_pm);
        set_if!(description);
        set_if!(verified);
        set_if!(location_run);
        set_if!(location_storage);
        set_if!(size_left2right);
        set_if!(size_front2back);
        set_if!(size_shut_height);
        set_if!(workcenter_primary);
        set_if!(workcenter_secondary);
        set_if!(weight_top);
        set_if!(weight_total);
        set_if!(status);
        set_if!(time_setup);
        set_if!(manufacturer);
        set_if!(operation_number);
        set_if!(asset_number);
        set_if!(job_number);
        set_if!(owner);
        set_if!(tonnage);
        set_if!(spm);
        set_if!(material_width);
        set_if!(feed_pitch);
        set_if!(tool_customer);
        set_if!(notes);
    }
}

async fn load_tool(ctx: &AppContext, id: i32) -> Result<tools::Model> {
    tools::Entity::find_by_id(id)
        .one(&ctx.db)
        .await?
        .ok_or_else(|| Error::Model(ModelError::EntityNotFound))
}

#[debug_handler]
pub async fn index(State(ctx): State<AppContext>) -> Result<Response> {
    let items = tools::Entity::find()
        .order_by_asc(tools::Column::Id)
        .all(&ctx.db)
        .await?;
    format::json(items)
}

#[debug_handler]
pub async fn show(Path(id): Path<i32>, State(ctx): State<AppContext>) -> Result<Response> {
    let item = load_tool(&ctx, id).await?;
    format::json(item)
}

#[debug_handler]
pub async fn create(
    State(ctx): State<AppContext>,
    Json(params): Json<ToolParams>,
) -> Result<Response> {
    //params.validate()?;

    let mut active: tools::ActiveModel = Default::default();
    params.apply_to_active(&mut active);

    let created: tools::Model = active.insert(&ctx.db).await?;
    format::json(created)
}

#[debug_handler]
pub async fn update(
    Path(id): Path<i32>,
    State(ctx): State<AppContext>,
    Json(params): Json<ToolParams>,
) -> Result<Response> {
    //params.validate()?;

    let existing = load_tool(&ctx, id).await?;
    let mut active = existing.into_active_model();
    params.apply_to_active(&mut active);

    let updated = active.update(&ctx.db).await?;
    format::json(updated)
}

#[debug_handler]
pub async fn remove(Path(id): Path<i32>, State(ctx): State<AppContext>) -> Result<Response> {
    let existing = load_tool(&ctx, id).await?;
    existing.delete(&ctx.db).await?;
    format::empty()
}

pub fn routes() -> Routes {
    use axum::routing::{delete, get, post, put};

    Routes::new()
        .prefix("/api/tools")
        .add("/", get(index))
        .add("/", post(create))
        .add("/{id}", get(show))
        .add("/{id}", put(update))
        .add("/{id}", delete(remove))
}
