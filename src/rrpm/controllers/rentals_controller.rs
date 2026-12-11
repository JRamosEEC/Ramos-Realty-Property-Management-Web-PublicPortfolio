use axum;
use axum::http::Uri;
use axum::extract;
use axum::Extension;
use axum::response::IntoResponse;
use crate::rrpm::middleware::translator_mode::TranslationMode;
use crate::rrpm::modules::mvc::controller::standard_controller::ControllerContext;
use crate::rrpm::modules::mvc::controller::standard_controller::Controller;
use crate::rrpm::modules::mvc::controller::standard_controller::PageController;

pub struct RentalsController{
    context: ControllerContext
}
impl Controller for RentalsController {
    fn get_context(&self) -> &ControllerContext {
        return &self.context;
    }
}
impl PageController for RentalsController {
    fn get_page_identifier(&self) -> &'static str {
        return "rentals";
    }

    fn get_page_title(&self) -> &'static str {
        return "RRPM Available Rentals"
    }

    fn get_page_description(&self) -> &'static str {
        return "View available rentals managed by Ramos Realty Property Management. Apply to a rental here."
    }
}

impl RentalsController {
    pub async fn index(uri: Uri, extract::State(state): extract::State<crate::AppState>, Extension(TranslationMode(translator_mode)): Extension<TranslationMode>) -> impl IntoResponse {
        let api_key = std::env::var("RENTEC_API_KEY").unwrap();
        let api_response = reqwest::get(format!(
            "https://secure.rentecdirect.com/owners/utilities/property_listings_JSON.php?key={api_key}"
        )).await.unwrap().text().await.unwrap(); //Remove unwraps 
        return (Self {
            context: ControllerContext {
                state: state,
                request_path: uri.path().to_string(),
                translation_mode: translator_mode,
                translation_locale: "en_US"
            }
        }).render("rentals.html.hbs", serde_json::json!({}), vec!["js/rentals.js"], std::collections::HashMap::from([
            ("rentalData", api_response.as_str())
        ])).await;
    }
}
