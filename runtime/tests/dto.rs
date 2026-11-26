use arcadia_framework::serde_json::{self, json};
use arcadia_macros::dto;

#[dto]
#[serde(rename_all = "camelCase")]
struct Response<T> {
    status_code: T,
}

#[dto(request)]
#[serde(rename_all = "camelCase")]
struct Request {
    status_code: u16,
}

#[test]
fn dto_uses_arcadias_serde_and_preserves_attributes() {
    let request: Request = serde_json::from_value(json!({"statusCode": 200})).unwrap();
    let response = Response { status_code: request.status_code };
    assert_eq!(serde_json::to_value(response).unwrap(), json!({"statusCode": 200}));
}
