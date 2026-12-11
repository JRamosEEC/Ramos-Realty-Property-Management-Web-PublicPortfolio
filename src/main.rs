use axum::response::IntoResponse;
use ramos_realty::rrpm::modules::mvc::storage::storage::SqlStorage;
use ramos_realty::rrpm::controllers::api::translation_controller::TranslationController;
use ramos_realty::rrpm::controllers::asset_controller::AssetController;
use ramos_realty::rrpm::controllers::home_controller::HomeController;
use ramos_realty::rrpm::controllers::rentals_controller::RentalsController;
use ramos_realty::rrpm::controllers::services_controller::ServicesController;
use ramos_realty::rrpm::controllers::contact_controller::ContactController;
use ramos_realty::rrpm::controllers::privacy_policy_controller::PrivacyPolicyController;

async fn not_found_handler() -> impl axum::response::IntoResponse {
    return axum::response::Redirect::to("/").into_response();
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    let app_state = ramos_realty::AppState::new(SqlStorage::new().await?);
    let app = axum::Router::new() /* Nesting strips the previous url which would be handy for filenames (Unnest this when switch to root path) */
        .route("/{*path}", axum::routing::get(not_found_handler))
        .route("/js/{*path}", axum::routing::get(AssetController::resource_handler))
        .route("/css/{*path}", axum::routing::get(AssetController::resource_handler))
        .route("/images/{*path}", axum::routing::get(AssetController::resource_handler))
        .route("/rest/translation/fetch", axum::routing::post(TranslationController::get_translation)) /* Update To New QUERY Method When I Can */
        .route("/rest/translation/save", axum::routing::post(TranslationController::update_translation))
        .route("/", axum::routing::get(HomeController::index))
        .route("/rentals", axum::routing::get(RentalsController::index))
        .route("/services", axum::routing::get(ServicesController::index))
        .route("/contact", axum::routing::get(ContactController::index))
        .route("/contact/submit", axum::routing::post(ContactController::contact_page_submit))
        .route("/privacy-policy", axum::routing::get(PrivacyPolicyController::index))
        .layer(axum::middleware::from_fn_with_state(
            app_state.clone(),
            ramos_realty::rrpm::middleware::translator_mode::translator_mode_middleware
        ))
        .layer(tower_http::cors::CorsLayer::new()
            .allow_origin("https://www.ramosrealtypropertymanagement.com".parse::<axum::http::HeaderValue>()?)
            .allow_headers([axum::http::header::CONTENT_TYPE])
            .allow_methods([
                axum::http::Method::GET,
                axum::http::Method::POST,
                axum::http::Method::PATCH,
                axum::http::Method::DELETE
            ]),
        )
        .with_state(app_state);
    axum::serve(tokio::net::TcpListener::bind("0.0.0.0:8090").await?, app).await?;
    return Ok(());
}
