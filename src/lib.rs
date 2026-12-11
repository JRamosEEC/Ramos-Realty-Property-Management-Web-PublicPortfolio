#![allow(clippy::redundant_field_names)]
use crate::rrpm::modules::mvc::storage::storage::SqlStorage;

pub mod rrpm;

#[derive(Clone)]
pub struct AppState {
    site_root_domain: String,
    sql_storage: SqlStorage,
    translation_markdown_options: comrak::Options<'static>
}
impl AppState {
    pub fn new(sql_storage: SqlStorage) -> Self {
        return Self {
            site_root_domain: std::env::var("SITE_ROOT_DOMAIN").expect("Site Root Domain Not Set"),
            sql_storage: sql_storage,
            translation_markdown_options: comrak::Options {
                extension: comrak::options::Extension {
                    autolink: false,
                    table: true,
                    strikethrough: true,
                    ..Default::default()
                },
                render: comrak::options::Render {
                    escape: true,
                    compact_html: true,
                    hardbreaks: true,
                    ..Default::default()
                },
                ..Default::default()
            }
        };
    }
}
