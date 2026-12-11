use axum;
use axum::http::Uri;
use axum::extract;
use axum::Extension;
use axum::response::IntoResponse;
use crate::rrpm::middleware::translator_mode::TranslationMode;
use crate::rrpm::modules::mvc::controller::standard_controller::ControllerContext;
use crate::rrpm::modules::mvc::controller::standard_controller::Controller;
use crate::rrpm::modules::mvc::controller::standard_controller::PageController;

pub struct ServicesController{
    context: ControllerContext
}
impl Controller for ServicesController {
    fn get_context(&self) -> &ControllerContext {
        return &self.context;
    }
}
impl PageController for ServicesController {
    fn get_page_identifier(&self) -> &'static str {
        return "services";
    }

    fn get_page_title(&self) -> &'static str {
        return "RRPM Menu Of Services"
    }

    fn get_page_description(&self) -> &'static str {
        return "Ramos Realty Property Management menu of services & service tier comparison"
    }
}

impl ServicesController {
    pub async fn index(uri: Uri, extract::State(state): extract::State<crate::AppState>, Extension(TranslationMode(translator_mode)): Extension<TranslationMode>) -> impl IntoResponse {
        return axum::response::Redirect::to("/").into_response();
        //return (Self {
        //    context: ControllerContext {
        //        state: state,
        //        request_path: uri.path().to_string(),
        //        translation_mode: translator_mode,
        //        translation_locale: "en_US"
        //    }
        //}).render("services.html.hbs", serde_json::json!({}), vec![], std::collections::HashMap::new()).await;
    }
}
