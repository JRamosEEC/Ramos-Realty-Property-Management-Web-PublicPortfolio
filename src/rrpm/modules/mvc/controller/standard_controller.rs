use axum;
use axum::response::IntoResponse;
use axum::response::Response;
use std::future::Future;
use sqlx::Row;
use crate::rrpm::modules::mvc::translator::translator;
use crate::rrpm::modules::mvc::renderer::handlebars_renderer;
use crate::rrpm::modules::mvc::renderer::template;
use crate::rrpm::modules::mvc::renderer::partial;
use crate::rrpm::modules::mvc::renderer::component;
use crate::rrpm::modules::mvc::renderer::head_script;
use crate::rrpm::modules::mvc::renderer::inline_script;

/*
* For Now I Just Want To Join The Shared Behavior & Get Translations On All The Pages
* I Think I May Change Controllers To Be Either A Decorator Pattern Around A Trait Controller
* Or A Builder Pattern On A Base Controller 
* Or Very Likely A Mix Of Both For Separate Controller Logic E.G. ApiController | HtmlController
* And A Builder On Those Decorators For Renderer | Auth | Translation | ...
*/

/* For Now Just Use Controller Context - Switch To A Generic ControllerContext Trait Later And Impl For A PageContext Later Typing As The Generic Trait */
#[derive(Clone)]
pub struct ControllerContext {
    pub state: crate::AppState,
    pub request_path: String, /* Pull Out When Switched To Generic */
    pub translation_mode: bool, /* Pull Out When Switched To Generic */
    pub translation_locale: &'static str /* Pull Out When Switched To Generic */
}
pub trait Controller: Send {
    fn get_context(&self) -> &ControllerContext;

    fn get_state(&self) -> &crate::AppState {
        &self.get_context().state
    }
}

pub trait PageController: Controller {
    fn get_page_identifier(&self) -> &'static str;

    fn get_page_title(&self) -> &'static str {
        return "Ramos Realty Property Management"
    }

    fn get_page_description(&self) -> &'static str {
        return "Ramos Realty Property Management - Professional property management services, tenant services, property maintenance, and local expertise."
    }

    fn layout(&self) -> &'static str {
        return "layout/default.html.hbs"; /* Locked To Handlebars May Just Want To Define Method & Make HandlebarPageController Or Leave To Renderer */
    }

    fn get_route_path(&self) -> &str {
        return &self.get_context().request_path;
    }

    fn get_locale(&self) -> &'static str {
        return self.get_context().translation_locale;
    }

    fn get_translation_mode(&self) -> bool {
        return self.get_context().translation_mode;
    }

    /* I was Trying To Avoid An All Encompassing Render Method But I'm Not Sure WHich Direction To Go Yet Just Get It Working*/
    fn render(&mut self, page_template: &'static str, template_data: serde_json::Value, scripts: Vec<&str>, js_variables: std::collections::HashMap<&str, &str>) ->  impl Future<Output = Response> + Send {
        async move {
            let translation_store_mutex: std::sync::Arc<std::sync::Mutex<translator::TranslationStore>> = std::sync::Arc::new(
                std::sync::Mutex::new(translator::TranslationStore::new())
            );
            let rendered_template = {
                //Two problems I'm working on.
                //One I have to polish up fixes to infra with new Partial enum etc
                //Two handlebras.register_template_file currently need to match filename or file path
                //I'll have to make a registry of translation to custom template_names tthat point to the file path
                let mut layout_renderer = handlebars_renderer::HandlebarsRenderer::new();
                let mut template = template::PageTemplate::new(
                    &mut layout_renderer,
                    "layout",
                    self.layout(),
                    template::TemplateData::TemplateData(serde_json::json!({})),
                );

                /* Head/Inline Script */
                let mut head_script = head_script::HeadScript::new();
                head_script.add_tag(head_script::HeadScriptTag::Title, vec![], self.get_page_title());
                head_script.add_tag(head_script::HeadScriptTag::Meta, vec![
                    ("name", "description"),
                    ("content", self.get_page_description())
                ], "");
                head_script.add_tag(head_script::HeadScriptTag::Meta, vec![
                    ("name", "og:type"),
                    ("content", "website")
                ], "");
                head_script.add_tag(head_script::HeadScriptTag::Meta, vec![
                    ("name", "og:site_name"),
                    ("content", "Ramos Realty Property Management")
                ], "");
                head_script.add_tag(head_script::HeadScriptTag::Meta, vec![
                    ("name", "og:title"),
                    ("content", self.get_page_title())
                ], "");
                head_script.add_tag(head_script::HeadScriptTag::Meta, vec![
                    ("name", "og:description"),
                    ("content", self.get_page_description())
                ], "");
                head_script.add_tag(head_script::HeadScriptTag::Meta, vec![
                    ("name", "og:locale"),
                    ("content", self.get_locale())
                ], "");
                head_script.add_tag(head_script::HeadScriptTag::Meta, vec![
                    ("name", "og:image"),
                    ("content", "https://www.ramosrealtypropertymanagement.com/images/realty-logo.png")
                ], "");
                head_script.add_tag(head_script::HeadScriptTag::Meta, vec![
                    ("name", "og:secure_url"),
                    ("content", "https://www.ramosrealtypropertymanagement.com/images/realty-logo.png")
                ], "");
                head_script.add_tag(head_script::HeadScriptTag::Meta, vec![("charset", "UTF-8")], "");
                head_script.add_tag(head_script::HeadScriptTag::Meta, vec![
                    ("name", "viewport"),
                    ("content", "width=device-width, initial-scale=1.0")
                ], "");
                head_script.add_tag(head_script::HeadScriptTag::Meta, vec![
                    ("http-equiv", "X-UA-Compatible"),
                    ("content", "id=edge")
                ], "");
                head_script.add_tag(head_script::HeadScriptTag::Link, vec![
                    ("rel", "icon"),
                    ("type", "image/x-icon"),
                    ("href", "images/favicon.ico"),
                ], "");
                head_script.add_tag(head_script::HeadScriptTag::Link, vec![
                    ("rel", "canonical"),
                    ("href", &format!("{}{}", "https://www.ramosrealtypropertymanagement.com", self.get_route_path())),
                ], "");
                head_script.add_tag(head_script::HeadScriptTag::Link, vec![
                    ("rel", "stylesheet"),
                    ("href", "https://fonts.googleapis.com/css?family=Poppins"),
                ], "");
                head_script.add_tag(head_script::HeadScriptTag::Link, vec![
                    ("rel", "stylesheet"),
                    ("href", "css/style.css")
                ], "");

                /* Once I add data to components add js & I would like to avoid cdn and download a static copy */
                head_script.add_tag(head_script::HeadScriptTag::Script, vec![
                    ("src", "https://ajax.googleapis.com/ajax/libs/jquery/3.7.1/jquery.min.js"),
                ], "");

                /* I'm going to cheap it out for now but a jsVar like system would be useful */
                head_script.add_tag(head_script::HeadScriptTag::Script, vec![], "
                    let varStore = {};

                    document.addEventListener('DOMContentLoaded', (event) => {
                        /* Set Copyright Date/Year */
                        document.getElementById('rrpm-footer-year').textContent = new Date().getFullYear();

                        /* Set Footer Property Management Badge Size */
                        const badge = document.querySelector('[data-pm-widget-root]'); /* Assume Only The Footer Badge Exists For Now */
                        if (badge && badge.shadowRoot && badge.shadowRoot.querySelector('.pm-widget-inner')) {
                            /* Add A Temporary Observer To Resize API Inserted Management Badge With No Sizing Control */
                            const badgeObserver = new MutationObserver((mutations, badgeObserver) => {
                                const image = badge.shadowRoot?.querySelector('img');
                                if (image) {
                                    image.style.setProperty('height', '70px', 'important');
                                }
                                badgeObserver.disconnect();
                            });
                            badgeObserver.observe(document.querySelector('[data-pm-widget-root]').shadowRoot.querySelector('.pm-widget-inner'), {
                                childList:     true,
                                subtree:       true
                            });
                        }
                    });

                    document.addEventListener('error', function () {
                        if (event.target.tagName === 'IMG' && !event.target.src.includes('images/realty-logo.png')) {
                            let originalCss = [
                                event.target.style.padding,
                                event.target.style.objectFit
                            ];
                            event.target.src = 'images/realty-logo.png';
                            event.target.style.padding = '10%';
                            event.target.style.objectFit = 'contain';

                            let removeDefaultImageEvent = function(event) {
                                if (!event.target.src.includes('images/realty-logo.png')) {
                                    event.target.style.padding = originalCss[0];
                                    event.target.style.objectFit = originalCss[1];
                                    event.target.removeEventListener('load', removeDefaultImageEvent);
                                }
                            }
                            event.target.addEventListener('load', removeDefaultImageEvent);
                        }
                    }, true);
                "); /* This can do for now */
                head_script.add_tag(head_script::HeadScriptTag::Script, vec![], &format!("varStore['currentPage'] = '{}';", self.get_page_identifier()));

                if self.get_translation_mode() {
                    head_script.add_tag(head_script::HeadScriptTag::Script, vec![
                        ("src", "js/translator.js"),
                    ], "");
                    template.add_partial(partial::Partial::Component(component::Component::new(
                        "translation-input",
                        "translation-input.html.hbs",
                        template::TemplateData::TemplateData(serde_json::json!({
                        })),
                    )));
                }
                head_script.add_tag(
                    head_script::HeadScriptTag::Script, vec![],
                    &js_variables
                        .into_iter()
                        .map(|(key, value)| format!("varStore[{}] = {};", serde_json::to_string(key).unwrap_or_default(), value))
                        .collect::<Vec<String>>()
                        .join("\n")
                );
                head_script.add_tag(head_script::HeadScriptTag::Script, scripts.into_iter().map(|script| ("src", script)).collect::<Vec<(&str, &str)>>(), "");

                /* Currently it was easier to add both to enum but I can make these one enum type like RawTemplate or Generator */
                template.add_partial(partial::Partial::HeadScript(head_script));
                template.add_partial(partial::Partial::InlineScript(inline_script::InlineScript::new()));

                /* Comonents */ //Would like to separate css style files for components
                template.add_partial(partial::Partial::Component(component::Component::new(
                    "navbar",
                    "navbar.html.hbs",
                    template::TemplateData::TemplateData(serde_json::json!({
                        "currentPage": self.get_page_identifier()
                    })),
                )));
                template.add_partial(partial::Partial::Component(component::Component::new(
                    "footer",
                    "footer.html.hbs",
                    template::TemplateData::TemplateData(serde_json::json!({})),
                )));

                /* Page Partial */ //Everything above essentially should be handled by server / application
                let mut page_renderer = handlebars_renderer::HandlebarsRenderer::new();
                page_renderer.register_translate_helper(&translation_store_mutex, self.get_translation_mode());

                let index_template = template::PageTemplate::new(
                    &mut page_renderer,
                    "content",
                    page_template,
                    template::TemplateData::TemplateData(template_data),
                );
                template.add_partial(partial::Partial::PageTemplate(index_template));

                match template.render() {
                    Ok(res) => res,
                    Err(err) => return err.into_response()
                }
            };

            let mut translation_store = std::sync::Arc::try_unwrap(translation_store_mutex)
                .expect("TranslationStore Still Has Other References")
                .into_inner()
                .unwrap();
            let mut translation_data = serde_json::json!({
                "translations": {}
            });
            if !translation_store.is_empty() {
                let mut translation_query: sqlx::QueryBuilder<sqlx::MySql> = sqlx::QueryBuilder::<sqlx::mysql::MySql>::new("\
                    SELECT translation.namespace, translation.tag, translation_content.content, translation_content.contains_markdown \
                    FROM translation \
                    LEFT JOIN translation_content ON translation_content.translation_id = translation.id \
                    WHERE \
                ");
                for (index, (namespace, tag)) in translation_store.iter().flat_map(|(namespace, tags)| tags.keys().map(move |tag| (namespace, tag))).enumerate() {
                    if index > 0 {
                        translation_query.push(" OR ");
                    }
                    translation_query
                        .push("(")
                            .push(" namespace = ").push_bind(namespace.0.as_ref())
                            .push(" AND tag = ").push_bind(tag.0.as_ref())
                        .push(")");
                }

                let result = match self.get_state().sql_storage.fetch_sql(translation_query).await {
                    Ok(result) => result,
                    Err(err) => return (axum::http::StatusCode::INTERNAL_SERVER_ERROR, err.to_string()).into_response()
                };
                for row in result {
                    let namespace: String = row.try_get("namespace").unwrap();
                    let tag: String = row.try_get("tag").unwrap();
                    match translation_store.get_translation_mut(namespace.as_str(), tag.as_str()) {
                        Some(translation) => {
                            let contains_markdown: bool = row.try_get("contains_markdown").unwrap();
                            let content: Option<String> = row.try_get::<Option<String>, _>("content").unwrap().map(|content| {
                                if contains_markdown { /* Practically No Occasion I Want Translation Changing DOM Structure Strip P-Tags (Ignore Mult-Paragraph That's Fine)*/
                                    let html = comrak::markdown_to_html(&content, &self.get_state().translation_markdown_options);
                                    match html.trim().strip_prefix("<p>").and_then(|s| s.strip_suffix("</p>")) { /* Look Into Manipulating Owned String To Not Copy */
                                        Some(inner) if !inner.contains("</p>") => inner.to_owned(),
                                        _ => html.to_owned(),
                                    }
                                } else {
                                    content
                                }
                            });
                            translation.set_content(content.unwrap_or_else(|| String::from("Un-labeled Content")).as_str());
                        }
                        None => ()
                    };
                }

                for (index, (namespace, tag, translation)) in translation_store.iter_mut().flat_map(|(namespace, tags)| {
                    tags.iter_mut().map(move |(tag, translation)| (namespace, tag, translation))
                }).enumerate() {
                    let content = translation.get_content().0.as_deref();
                    match content {
                        Some(content) => { /* For Now Insert One-By-One No Need To Batch - This Is A Translation Mode Only Cost */
                            let translations = translation_data["translations"].as_object_mut().unwrap();
                            let namespace_data = translations.entry(namespace.0.to_string()).or_insert_with(|| serde_json::json!({}));
                            namespace_data.as_object_mut().unwrap().insert(tag.0.to_string(), serde_json::json!(translation.get_content().0));
                        },
                        None => ()
                    };
                }
            }

            let rendered_template = match String::from_utf8(rendered_template) {
                Ok(res) => res,
                Err(err) => return (axum::http::StatusCode::INTERNAL_SERVER_ERROR, err.to_string()).into_response()
            };

            let mut layout_renderer = handlebars_renderer::HandlebarsRenderer::new();
            let mut translation_template = template::LambdaTemplate::new(
                &mut layout_renderer,
                rendered_template,
                template::TemplateData::TemplateData(translation_data),
            );
            return match translation_template.render() {
                Ok(html) =>  axum::response::Html(html).into_response(),
                Err(err) => err.into_response()
            };
        }
    }
}
