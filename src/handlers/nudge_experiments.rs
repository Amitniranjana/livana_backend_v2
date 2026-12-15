use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::{
    app_state::AppState,
    dtos::nudge::{
        CreateExperimentRequest, SendNudgeRequest, UpdateExperimentRequest,
        UpdateNudgeOutcomeRequest,
    },
    services::nudge_service,
};

pub async fn create_experiment(
    State(state): State<AppState>,
    Json(payload): Json<CreateExperimentRequest>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    match nudge_service::create_experiment(&state.db, &payload).await {
        Ok(exp) => Ok(Json(json!({ "success": true, "data": exp }))),
        Err(e) => Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "success": false, "message": e })),
        )),
    }
}

pub async fn list_experiments(
    State(state): State<AppState>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    match nudge_service::list_experiments(&state.db).await {
        Ok(exps) => Ok(Json(json!({ "success": true, "data": exps }))),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "success": false, "message": e })),
        )),
    }
}

pub async fn update_experiment(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateExperimentRequest>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    match nudge_service::update_experiment(&state.db, id, &payload).await {
        Ok(exp) => Ok(Json(json!({ "success": true, "data": exp }))),
        Err(e) => {
            let code = if e.contains("not found") {
                StatusCode::NOT_FOUND
            } else {
                StatusCode::BAD_REQUEST
            };
            Err((code, Json(json!({ "success": false, "message": e }))))
        }
    }
}

pub async fn get_experiment_results(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    match nudge_service::get_experiment_results(&state.db, id).await {
        Ok(results) => Ok(Json(json!({ "success": true, "data": results }))),
        Err(e) => {
            let code = if e.contains("not found") {
                StatusCode::NOT_FOUND
            } else {
                StatusCode::INTERNAL_SERVER_ERROR
            };
            Err((code, Json(json!({ "success": false, "message": e }))))
        }
    }
}

pub async fn preview_tenant_strategy(
    State(state): State<AppState>,
    Path(tenant_id): Path<Uuid>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    match nudge_service::resolve_nudge_strategy(&state.db, tenant_id).await {
        Ok(strategy) => Ok(Json(json!({ "success": true, "data": strategy }))),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "success": false, "message": e })),
        )),
    }
}

pub async fn send_nudge_reminder(
    State(state): State<AppState>,
    Json(payload): Json<SendNudgeRequest>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    match nudge_service::send_nudge_for_tenant(
        &state.db,
        payload.tenant_id,
        payload.zero_deposit_id,
        payload.message.as_deref(),
    )
    .await
    {
        Ok(res) => Ok(Json(json!({
            "success": true,
            "data": {
                "log_id": res.log_id,
                "strategy": res.strategy
            }
        }))),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "success": false, "message": e })),
        )),
    }
}

pub async fn update_nudge_outcome(
    State(state): State<AppState>,
    Path(log_id): Path<Uuid>,
    Json(payload): Json<UpdateNudgeOutcomeRequest>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    match nudge_service::update_nudge_outcome(
        &state.db,
        log_id,
        &payload.outcome,
        payload.paid_at,
    )
    .await
    {
        Ok(()) => Ok(Json(json!({
            "success": true,
            "message": "Nudge outcome updated"
        }))),
        Err(e) => {
            let code = if e.contains("not found") {
                StatusCode::NOT_FOUND
            } else {
                StatusCode::BAD_REQUEST
            };
            Err((code, Json(json!({ "success": false, "message": e }))))
        }
    }
}
