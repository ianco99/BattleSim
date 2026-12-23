use axum::Router;
use axum::http::{HeaderValue, Method, StatusCode, header};
use axum::routing::get;
use tower_http::cors::CorsLayer;
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::set_header::SetResponseHeaderLayer;
use tower_http::trace::TraceLayer;

use crate::ApplicationState;
use crate::accounts::AccountRoutes;
use crate::characters::CharacterRoutes;
use crate::compendium::CompendiumRoutes;
use crate::homebrew::HomebrewRoutes;
use crate::rooms::RoomRoutes;
use crate::simulations::SimulationRoutes;

pub struct ApiRouter;

impl ApiRouter {
    const MAXIMUM_BODY_IN_BYTES: usize = 256 * 1024;

    pub fn create(state: ApplicationState) -> Router {
        let cross_origin_layer: CorsLayer = CorsLayer::new()
            .allow_origin(state.configuration.allowed_origins.clone())
            .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
            .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE]);

        Router::new()
            .route("/health", get(StatusCode::NO_CONTENT))
            .merge(AccountRoutes::create())
            .merge(CharacterRoutes::create())
            .merge(CompendiumRoutes::create())
            .merge(HomebrewRoutes::create())
            .merge(RoomRoutes::create())
            .merge(SimulationRoutes::create())
            .layer(RequestBodyLimitLayer::new(ApiRouter::MAXIMUM_BODY_IN_BYTES))
            .merge(RoomRoutes::create_uploads())
            .layer(cross_origin_layer)
            .layer(SetResponseHeaderLayer::overriding(
                header::X_CONTENT_TYPE_OPTIONS,
                HeaderValue::from_static("nosniff"),
            ))
            .layer(TraceLayer::new_for_http())
            .with_state(state)
    }
}
