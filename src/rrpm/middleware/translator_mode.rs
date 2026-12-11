use axum;
use axum::extract;
use axum::middleware;
use axum::response;
use axum::response::IntoResponse;

#[derive(Clone)]
pub struct TranslationMode(pub bool);

#[derive(serde::Deserialize)]
struct TranslatorParams {
    auth: Option<String>
}

pub async fn translator_mode_middleware(extract::State(state): extract::State<crate::AppState>, mut request: extract::Request, next: middleware::Next) -> response::Response {
    let domain = request.headers().get(axum::http::header::HOST)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(':').next())
        .and_then(|value| value.strip_suffix(&state.site_root_domain))
        .and_then(|value| value.strip_suffix('.'));
    if domain == Some("translation") { /* Auth Is Obviously Temporary */
        let cookies = axum_extra::extract::CookieJar::from_headers(request.headers());
        let cookie_valid = cookies.get("translation-auth")
            .is_some_and(|cookie| cookie.value() == std::env::var("TRANSLATION_KEY").unwrap());
        let query_valid = extract::Query::<TranslatorParams>::try_from_uri(request.uri()).ok()
            .and_then(|extract::Query(params)| params.auth)
            .is_some_and(|auth| auth == std::env::var("TRANSLATION_KEY").unwrap());
        if !cookie_valid && !query_valid {
            return axum::http::StatusCode::UNAUTHORIZED.into_response();
        }
        request.extensions_mut().insert(TranslationMode(true));

        let mut response = next.run(request).await;
        if query_valid && !cookie_valid {
            let cookie = axum_extra::extract::cookie::Cookie::build(("translation-auth", "rrpm-temporary-password"))
                .path("/")
                .http_only(false)
                .secure(true)
                .same_site(axum_extra::extract::cookie::SameSite::Lax)
                .build();
            response.headers_mut().append(axum::http::header::SET_COOKIE, cookie.to_string().parse().unwrap());
        }
        return response;
    } else {
        request.extensions_mut().insert(TranslationMode(false));
        return next.run(request).await;
    }
}
