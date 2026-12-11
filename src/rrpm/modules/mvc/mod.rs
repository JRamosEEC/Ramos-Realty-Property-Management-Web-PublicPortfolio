pub mod controller {
    pub mod standard_controller;
}

pub mod http {
    pub mod json;
}

pub mod storage {
    pub mod storage;
}

pub mod renderer {
    pub mod renderer;
    pub mod handlebars_renderer;
    pub mod template;
    pub mod partial;
    pub mod component;
    pub mod head_script;
    pub mod inline_script;
}

pub mod translator {
    pub mod translator;
}
