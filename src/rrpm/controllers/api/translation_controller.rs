use axum;
use axum::extract;
use axum_extra::extract::Host;
use axum::response::{IntoResponse, Response};
use sqlx::Row;
use crate::rrpm::modules::mvc::controller::standard_controller::ControllerContext;
use crate::rrpm::modules::mvc::controller::standard_controller::Controller;

pub struct TranslationController{
    context: ControllerContext
}
impl Controller for TranslationController {
    fn get_context(&self) -> &ControllerContext {
        return &self.context;
    }
}

#[derive(serde::Deserialize)]
pub struct GetParams {
    namespace: String,
    tag: String,
}

#[derive(serde::Deserialize)]
pub struct UpdateParams {
    auth: String,
    namespace: String,
    tag: String,
    content: String
}

impl TranslationController {
    pub async fn get_translation(state: extract::State<crate::AppState>, params: extract::Json<GetParams>) -> Result<Response, (axum::http::StatusCode, String)> {
        let mut translation_query: sqlx::QueryBuilder<sqlx::MySql> = sqlx::QueryBuilder::<sqlx::mysql::MySql>::new("\
            SELECT translation_content.content, translation_content.contains_markdown FROM translation LEFT JOIN translation_content ON translation_content.translation_id = translation.id WHERE 
        ");
        translation_query.push(" namespace = ").push_bind(&params.namespace).push(" AND tag = ").push_bind(&params.tag);

        let result = state.sql_storage.fetch_optional(translation_query).await.map_err(|err| {
            return (axum::http::StatusCode::INTERNAL_SERVER_ERROR, err.to_string())
        })?;
        if let Some(row) = result {
            let content = row.try_get::<Option<String>, _>("content").map_err(|err| {
                return (axum::http::StatusCode::INTERNAL_SERVER_ERROR, err.to_string())
            })?.unwrap_or_default();
            let contains_markdown = row.try_get::<Option<bool>, _>("contains_markdown").map_err(|err| {
                return (axum::http::StatusCode::INTERNAL_SERVER_ERROR, err.to_string())
            })?.unwrap_or_default();
            return Ok(axum::Json(serde_json::json!({
                "content": content,
                "rendered_content": match contains_markdown {
                    true => comrak::markdown_to_html(&content, &state.translation_markdown_options),
                    false => content
                }
            })).into_response());
        }
        return Ok(axum::Json(serde_json::json!({ "content": "" })).into_response());
    }

    pub async fn update_translation(Host(host): Host, state: extract::State<crate::AppState>, params: extract::Json<UpdateParams>) -> Result<Response, (axum::http::StatusCode, String)> {
        let translator_mode = match host.split(':').next() {
            Some(hostname) => hostname
                .strip_suffix(&state.site_root_domain)
                .and_then(|prefix| prefix.strip_suffix('.')) == Some("translation")
                && params.auth == std::env::var("TRANSLATION_KEY").unwrap(), /* Obviously A Temporary Solution - Also I Think I Can Use The Middleware now */
            None => false
        };
        if !translator_mode {
            return Ok(axum::Json(serde_json::json!({
                "success": true
            })).into_response());
        }

        let mut translation_query: sqlx::QueryBuilder<sqlx::MySql> = sqlx::QueryBuilder::<sqlx::mysql::MySql>::new("\
            INSERT INTO translation (namespace, tag) VALUES 
        ");
        translation_query
            .push("(")
                .push("").push_bind(params.namespace.to_owned())
                .push(", ").push_bind(params.tag.to_owned())
            .push(") ON DUPLICATE KEY UPDATE id = LAST_INSERT_ID(id)");
        let result = state.sql_storage.execute_sql(translation_query).await.map_err(|err| {
            return (axum::http::StatusCode::INTERNAL_SERVER_ERROR, err.to_string())
        })?;

        let translation_id = result.last_insert_id();
        let contains_markdown = comrak::parse_document(&comrak::Arena::new(), &params.content, &state.translation_markdown_options).descendants().any(|node| {
            matches!(
                node.data.borrow().value,
                comrak::nodes::NodeValue::Strong
                    | comrak::nodes::NodeValue::Emph
                    | comrak::nodes::NodeValue::Strikethrough
                    | comrak::nodes::NodeValue::Code(_)
                    | comrak::nodes::NodeValue::CodeBlock(_)
                    | comrak::nodes::NodeValue::Link(_)
                    | comrak::nodes::NodeValue::Image(_)
                    | comrak::nodes::NodeValue::List(_)
                    | comrak::nodes::NodeValue::Heading(_)
                    | comrak::nodes::NodeValue::BlockQuote
                    | comrak::nodes::NodeValue::ThematicBreak
                    | comrak::nodes::NodeValue::LineBreak
                    | comrak::nodes::NodeValue::SoftBreak
                    | comrak::nodes::NodeValue::Table(_)
                    | comrak::nodes::NodeValue::HtmlInline(_)
                    | comrak::nodes::NodeValue::HtmlBlock(_)
            )
        });

        let mut translation_content_query: sqlx::QueryBuilder<sqlx::MySql> = sqlx::QueryBuilder::<sqlx::mysql::MySql>::new("\
            INSERT INTO translation_content (translation_id, locale, content, contains_markdown) VALUES 
        ");
        translation_content_query
            .push("(")
                .push_bind(translation_id)
                .push(", ").push_bind("en_US")
                .push(", ").push_bind(params.content.to_owned())
                .push(", ").push_bind(contains_markdown)
            .push(") ON DUPLICATE KEY UPDATE content = ").push_bind(params.content.to_owned())
            .push(", contains_markdown = ")
            .push_bind(contains_markdown);
        state.sql_storage.execute_sql(translation_content_query).await.map_err(|err| {
            return (axum::http::StatusCode::INTERNAL_SERVER_ERROR, err.to_string())
        })?;
        return Ok(axum::Json(serde_json::json!({
            "success": true
        })).into_response());
    }
}
