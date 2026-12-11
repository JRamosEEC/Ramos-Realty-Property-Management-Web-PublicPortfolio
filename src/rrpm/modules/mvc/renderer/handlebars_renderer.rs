use crate::rrpm::modules::mvc::renderer::renderer;
use crate::rrpm::modules::mvc::translator::translator;
use handlebars::{
    Context, Handlebars, Helper, HelperResult, Output,
    RenderContext, RenderError, RenderErrorReason,
};


pub struct HandlebarsRenderer {
    handlebars: Handlebars<'static>
}
impl HandlebarsRenderer {
    pub fn new() -> Self {
        return HandlebarsRenderer {
            handlebars: Handlebars::new()
        };
    }

    pub fn register_translate_helper(&mut self, state: &std::sync::Arc<std::sync::Mutex<translator::TranslationStore>>, translator_mode: bool) {
        let state = std::sync::Arc::clone(state);
        self.handlebars.register_helper(
            "translate",
            Box::new(move |h: &Helper<'_>, _: &Handlebars<'_>, _: &Context, _: &mut RenderContext<'_, '_>, out: &mut dyn Output| -> HelperResult {
                let tag = h.param(0).and_then(|p| p.value().as_str()).ok_or_else(|| {
                    return RenderError::from(
                        RenderErrorReason::Other(
                            "Missing translation tag".into()
                        )
                    );
                })?;
                let namespace = h.param(1).and_then(|p| p.value().as_str()).ok_or_else(|| {
                    return RenderError::from(
                        RenderErrorReason::Other(
                            "Missing translation namespace".into()
                        )
                    );
                })?;

                let mut guard = state.lock().map_err(|_| {
                    return RenderError::from(
                        RenderErrorReason::Other(
                            "Mutex Poisoned".into()
                        )
                    );
                })?;

                let mut translation_identity = translator::TranslationIdentity::new(
                    translator::TranslationNamespace(std::sync::Arc::from(namespace)),
                    translator::TranslationTag(std::sync::Arc::from(tag))
                );
                if translator_mode {
                    translation_identity.set_content("Un-labeled Content");
                    out.write(&format!(
                        "<span class='translation-tag' translation-namespace='{}' translation-tag='{}' rrpm-translation>{{{{{{translations.[{}].[{}]}}}}}}</span>",
                        namespace,
                        tag,
                        namespace,
                        tag
                    ))?;
                } else {
                    out.write(&format!("{{{{{{translations.[{}].[{}]}}}}}}", namespace, tag))?;
                }
                guard.add_translation(translation_identity);
                return Ok(());
            }));
    }
}
impl renderer::Renderer for HandlebarsRenderer {
    fn render(
        &mut self,
        template_name: &str,
        template_path: &str,
        data: &serde_json::Value
    ) -> Result<Vec<u8>, (axum::http::StatusCode, String)> {
        let mut response: Vec<u8> = vec![];
        match self.handlebars.register_template_file(template_name, template_path) {
            Ok(res) => res,
            Err(err) => return Err((axum::http::StatusCode::NOT_FOUND, format!("File not found: {}", err))),
        };
        response.append(&mut match self.handlebars.render(template_name, &data) {
            Ok(res) => res.into_bytes(),
            Err(err) => return Err((axum::http::StatusCode::INTERNAL_SERVER_ERROR, format!("File read error: {}", err))),
        });
        return Ok(response);
    }

    fn render_from_string(
        &mut self,
        template_source: &str,
        data: &serde_json::Value
    ) -> Result<Vec<u8>, (axum::http::StatusCode, String)> {
        let mut response: Vec<u8> = vec![];
        response.append(&mut match self.handlebars.render_template(template_source, &data) {
            Ok(res) => res.into_bytes(),
            Err(err) => return Err((axum::http::StatusCode::INTERNAL_SERVER_ERROR, format!("File read error: {}", err))),
        });
        return Ok(response);
    }
}
