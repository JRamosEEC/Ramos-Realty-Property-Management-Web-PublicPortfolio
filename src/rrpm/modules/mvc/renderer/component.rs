use handlebars;
use crate::rrpm::modules::mvc::renderer::template;

//For now not supporting sub-Component, but essentially functionally equivalent to PageTemplate
pub struct Component {
    pub template_name: &'static str,
    pub template_path: String,
    pub template_data: template::TemplateData
}
impl Component {
    pub fn new(template_name: &'static str, file_name: &'static str, template_data: template::TemplateData) -> Component {
        let component_dir = String::from("./src/view/components/");
        return Component { 
            template_name: template_name,
            template_path: component_dir + file_name,
            template_data: template_data,
        };
    }

    pub fn add_data(&mut self, template_data: template::TemplateData) {
        //Apppend two TemplateData's?
    }
}
impl template::Template for Component {
    fn get_name(&self) -> &str {
        return self.template_name;
    }

    fn render(&mut self) -> Result<Vec<u8>, (axum::http::StatusCode, String)> {
        let mut handlebars = handlebars::Handlebars::new(); //Trying to avoid lifetimes, only construct on render
        match handlebars.register_template_file(self.get_name(), &self.template_path) {
            Ok(res) => res,
            Err(err) => return Err((axum::http::StatusCode::NOT_FOUND, format!("File not found: {}", err))),
        };
        let template_data = match &self.template_data {
            template::TemplateData::TemplateData(data) => Some(data),
            template::TemplateData::None => None,
        };

        return match handlebars.render(self.get_name(), &template_data) {
            Ok(res) => Ok(res.into_bytes()),
            Err(err) => Err((axum::http::StatusCode::INTERNAL_SERVER_ERROR, format!("File read error: {}", err))),
        };
    }
}

