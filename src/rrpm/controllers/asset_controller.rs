use axum;
use mime_guess;
use tokio::io::AsyncReadExt;
use crate::rrpm::modules::mvc::controller::standard_controller::ControllerContext;
use crate::rrpm::modules::mvc::controller::standard_controller::Controller;

pub struct AssetController{
    context: ControllerContext
}
impl Controller for AssetController {
    fn get_context(&self) -> &ControllerContext {
        return &self.context;
    }
}

impl AssetController { /* Two Notes Here Should Look Into Nginx Sendfile For Efficiency & JS Should Be Minified (It Is On Docker Builds But I Need To Switch To Dist Dir) */
    pub async fn resource_handler(uri: axum::http::Uri) -> impl axum::response::IntoResponse {
        let resource_path = "./src/public/";
        let file_path = resource_path.to_owned() + uri.path();
        let mut file = match tokio::fs::File::open(&file_path).await {
            Ok(file) => file,
            Err(err) => return Err((
                axum::http::StatusCode::NOT_FOUND, format!("File not found: {}", err)
            )),
        };

        let mut file_contents = vec![];
        match file.read_to_end(&mut file_contents).await {
            Ok(res) => res,
            Err(err) => return Err((
                axum::http::StatusCode::INTERNAL_SERVER_ERROR, format!("File read error: {}", err)
            )),
        };
        return Ok(([(
            axum::http::header::CONTENT_TYPE,
            mime_guess::from_path(file_path).first_or_octet_stream().to_string() + "; charset=utf-8"
        )], file_contents));
    }
}
