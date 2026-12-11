
/*
* This covers most of JS types & hopefully all that an API would use
#[derive(Debug, serde::Serialize, serde::Deserialize)]
#[derive(Debug, serde::Serialize, serde::Deserialize)]
*/
#[derive(Debug, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum JsonApiResponse {
    String(Option<String>),
    Number(Option<i32>),
    BigInt(Option<i64>),
    Bool(Option<bool>),
    Array(Vec<JsonApiResponse>),
    Object(std::collections::HashMap<String, JsonApiResponse>),
    Unknown
}
/* Would Like Type Matching */
//impl JsonApiResponse {
//    fn is_object(&self) -> bool {
//        match *self {
//            JsonApiResponse::Array(Vec<JsonApiResponse>) => true,
//            _ => false,
//        }
//    }
//}
