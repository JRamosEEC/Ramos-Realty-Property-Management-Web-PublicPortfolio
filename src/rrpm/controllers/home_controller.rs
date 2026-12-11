use axum;
use axum::http::Uri;
use axum::extract::State;
use axum::Extension;
use axum::response::IntoResponse;
use crate::rrpm::middleware::translator_mode::TranslationMode;
use crate::rrpm::modules::mvc::controller::standard_controller::ControllerContext;
use crate::rrpm::modules::mvc::controller::standard_controller::Controller;
use crate::rrpm::modules::mvc::controller::standard_controller::PageController;

pub struct HomeController{
    context: ControllerContext
}
impl Controller for HomeController {
    fn get_context(&self) -> &ControllerContext {
        return &self.context;
    }
}
impl PageController for HomeController {
    fn get_page_identifier(&self) -> &'static str {
        return "home";
    }

    fn get_page_title(&self) -> &'static str {
        return "Ramos Realty Property Management"
    }

    fn get_page_description(&self) -> &'static str {
        return "Ramos Realty Property Management - Professional property management services, tenant services, property maintenance, and local expertise."
    }
}

impl HomeController {
    pub async fn index(uri: Uri, State(state): State<crate::AppState>, Extension(TranslationMode(translator_mode)): Extension<TranslationMode>) -> impl IntoResponse {
        return (Self {
            context: ControllerContext {
                state: state,
                request_path: uri.path().to_string(),
                translation_mode: translator_mode,
                translation_locale: "en_US"
            }
        }).render("index.html.hbs", serde_json::json!({}), vec![], std::collections::HashMap::new()).await;
    }
}
