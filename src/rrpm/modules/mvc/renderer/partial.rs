use crate::rrpm::modules::mvc::renderer::template;
use crate::rrpm::modules::mvc::renderer::component;
use crate::rrpm::modules::mvc::renderer::head_script;
use crate::rrpm::modules::mvc::renderer::inline_script;

pub enum Partial<'a> {
    HeadScript(head_script::HeadScript),
    InlineScript(inline_script::InlineScript),
    PageTemplate(template::PageTemplate<'a>),
    Component(component::Component),
}
impl<'a> template::Template for Partial<'a> {
    fn get_name(&self) -> &str {
        match self {
            Partial::HeadScript(head) => return &head.template_name,
            Partial::InlineScript(inline) => return &inline.template_name,
            Partial::PageTemplate(template) => return &template.template_name,
            Partial::Component(component) => return &component.template_name,
        }
    }

    fn render(&mut self) -> Result<Vec<u8>, (axum::http::StatusCode, String)> {
        match self {
            Partial::HeadScript(head) => return head.render(),
            Partial::InlineScript(inline) => return inline.render(),
            Partial::PageTemplate(template) => return template.render(),
            Partial::Component(component) => return component.render(),
        }
    }
}

