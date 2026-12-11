use axum;
use axum::http::Uri;
use axum::extract;
use axum::Extension;
use axum::response::IntoResponse;
use lettre::Transport;
use crate::rrpm::modules::mvc::http::json;
use crate::rrpm::middleware::translator_mode::TranslationMode;
use crate::rrpm::modules::mvc::controller::standard_controller::ControllerContext;
use crate::rrpm::modules::mvc::controller::standard_controller::Controller;
use crate::rrpm::modules::mvc::controller::standard_controller::PageController;

pub struct ContactController{
    context: ControllerContext
}
impl Controller for ContactController {
    fn get_context(&self) -> &ControllerContext {
        return &self.context;
    }
}
impl PageController for ContactController {
    fn get_page_identifier(&self) -> &'static str {
        return "contact";
    }

    fn get_page_title(&self) -> &'static str {
        return "Contact RRPM"
    }

    fn get_page_description(&self) -> &'static str {
        return "Contact Ramos Realty Property Management - Professional property management services, tenant services, property maintenance, and local expertise."
    }
}

impl ContactController {
    pub async fn index(uri: Uri, extract::State(state): extract::State<crate::AppState>, Extension(TranslationMode(translator_mode)): Extension<TranslationMode>) -> impl IntoResponse {
        return (Self {
            context: ControllerContext {
                state: state,
                request_path: uri.path().to_string(),
                translation_mode: translator_mode,
                translation_locale: "en_US"
            }
        }).render("contact.html.hbs", serde_json::json!({}), vec![], std::collections::HashMap::new()).await;
    }

    pub async fn contact_page_submit(axum::Form(body): axum::Form<json::JsonApiResponse>) -> axum::response::Response {
        let json::JsonApiResponse::Object(data) = body else { /* Look To Remove Unwraps Later */
            return axum::response::Redirect::to("/contact?result=unknown").into_response();
        };

        /* Dual Style Honey Pot One Strict Value & One Strict Empty - Exclude Name On Client So It's Not Immediately Inferable & Hide Errors */
        let valued_honeypot: &str = match data.get("require-input") {
            Some(json::JsonApiResponse::String(value)) => value.as_deref().unwrap_or(""),
            None => "",
            _ => {
                return axum::response::Redirect::to("/contact?result=success").into_response();
            }
        };
        if valued_honeypot != "136f27c6fe3a667599cc39d3c81076a8" {
            return axum::response::Redirect::to("/contact?result=success").into_response();
        }

        let empty_honeypot: &str = match data.get("invoice-number") {
            Some(json::JsonApiResponse::String(value)) => value.as_deref().unwrap_or(""),
            None => "",
            _ => {
                return axum::response::Redirect::to("/contact?result=success").into_response();
            }
        };
        if empty_honeypot != "" {
            return axum::response::Redirect::to("/contact?result=success").into_response();
        }

        /* Normal Form Fields Ensure Required Fields Have Values */
        let name: &str = match data.get("name") {
            Some(json::JsonApiResponse::String(value)) => value.as_deref().unwrap_or(""),
            None => "",
            _ => {
                return axum::response::Redirect::to("/contact?result=name-invalid").into_response();
            }
        };
        if name == "" {
            return axum::response::Redirect::to("/contact?result=name-invalid").into_response();
        }

        let email: &str = match data.get("email") {
            Some(json::JsonApiResponse::String(value)) => value.as_deref().unwrap_or(""),
            None => "",
            _ => {
                return axum::response::Redirect::to("/contact?result=email-invalid").into_response();
            }
        };
        if email == "" {
            return axum::response::Redirect::to("/contact?result=email-invalid").into_response();
        }

        let message: &str = match data.get("message") {
            Some(json::JsonApiResponse::String(value)) => value.as_deref().unwrap_or(""),
            None => "",
            _ => {
                return axum::response::Redirect::to("/contact?result=message-invalid").into_response();
            }
        };
        if message == "" {
            return axum::response::Redirect::to("/contact?result=message-invalid").into_response();
        }

        /* Non-Required Form Fields */
        let phone: &str = match data.get("phone") {
            Some(json::JsonApiResponse::String(value)) => value.as_deref().unwrap_or(""),
            _ => ""
        };
        let sms_agreement = match data.get("smsAgreement") {
            Some(json::JsonApiResponse::String(s)) => s.clone().unwrap_or("0".to_string()),
            _ => "0".to_string(),
        };

        let email = lettre::Message::builder()
            .from("web-rrpm@rrpm.llc".parse().unwrap())
            .to("info@rrpm.llc".parse().unwrap())
            .subject(format!("Contact Request - {}", email))
            .body(format!("Contact Request\nname: {}\nemail: {}\nphone: {}\nSMS opt-in: {}\n\nmessage: {}",
                name,
                email,
                phone,
                sms_agreement,
                message
            )).unwrap();
        let mailer = lettre::SmtpTransport::relay("smtp.gmail.com").unwrap().credentials(
            lettre::transport::smtp::authentication::Credentials::new(
                "info@rrpm.llc".to_string(), std::env::var("SMTP_KEY").unwrap_or_default()
            )
        ).build();

        return match mailer.send(&email) {
            Ok(_) => axum::response::Redirect::to("/contact?result=success").into_response(),
            Err(_) => axum::response::Redirect::to("/contact?result=unknown").into_response()
        };
    }

}
