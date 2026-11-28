pub mod access;
pub mod auth;
pub mod config;
pub mod error;
pub mod models;
pub mod routes;

use std::sync::Arc;

use axum::{
    Router,
    routing::{delete, get, post},
};
use sqlx::PgPool;
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use utoipa::{
    Modify, OpenApi,
    openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme},
};

use crate::{
    auth::GoogleVerifier,
    config::Config,
    routes::{auth as auth_routes, balances, expenses, groups},
};

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub config: Arc<Config>,
    pub google: Arc<GoogleVerifier>,
}

impl AppState {
    pub fn new(db: PgPool, config: Config) -> Self {
        let google = Arc::new(GoogleVerifier::new(config.google_client_ids.clone()));
        Self {
            db,
            config: Arc::new(config),
            google,
        }
    }
}

struct BearerAuth;
impl Modify for BearerAuth {
    fn modify(&self, api: &mut utoipa::openapi::OpenApi) {
        api.components
            .get_or_insert_with(Default::default)
            .add_security_scheme(
                "bearer",
                SecurityScheme::Http(
                    HttpBuilder::new()
                        .scheme(HttpAuthScheme::Bearer)
                        .bearer_format("JWT")
                        .build(),
                ),
            );
    }
}

#[derive(OpenApi)]
#[openapi(
    info(title = "FareShare API", version = "1.0.0"),
    paths(
        auth_routes::google_login, auth_routes::dev_login, auth_routes::me, auth_routes::delete_me,
        groups::list_groups, groups::create_group, groups::get_group, groups::delete_group,
        groups::add_member, groups::remove_member, groups::set_role,
        expenses::list_expenses, expenses::create_expense, expenses::get_expense,
        expenses::update_expense, expenses::delete_expense,
        balances::get_balances,
    ),
    modifiers(&BearerAuth)
)]
pub struct ApiDoc;

pub fn app(state: AppState) -> Router {
    let v1 = Router::new()
        .route("/auth/google", post(auth_routes::google_login))
        .route("/auth/dev", post(auth_routes::dev_login))
        .route("/me", get(auth_routes::me).delete(auth_routes::delete_me))
        .route(
            "/groups",
            get(groups::list_groups).post(groups::create_group),
        )
        .route(
            "/groups/{group_id}",
            get(groups::get_group).delete(groups::delete_group),
        )
        .route("/groups/{group_id}/members", post(groups::add_member))
        .route(
            "/groups/{group_id}/members/{user_id}",
            delete(groups::remove_member).patch(groups::set_role),
        )
        .route(
            "/groups/{group_id}/expenses",
            get(expenses::list_expenses).post(expenses::create_expense),
        )
        .route(
            "/expenses/{expense_id}",
            get(expenses::get_expense)
                .put(expenses::update_expense)
                .delete(expenses::delete_expense),
        )
        .route("/groups/{group_id}/balances", get(balances::get_balances));

    Router::new()
        .route("/health", get(|| async { "ok" }))
        .nest("/v1", v1)
        .merge(
            utoipa_swagger_ui::SwaggerUi::new("/swagger")
                .url("/api-docs/openapi.json", ApiDoc::openapi()),
        )
        // Auth is via bearer header (no cookies), so permissive CORS is safe.
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
