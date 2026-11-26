mod fixture;

use arcadia_framework::http::response::ResponseFormatting;
use fixture::{get_json, router};
use serde_json::json;

#[tokio::test]
async fn response_presets_document_statuses_and_register_nested_schema_dependencies() {
    let router = router(ResponseFormatting::default());
    let spec = get_json(&router, "/docs/openapi.json").await;
    let responses = &spec["paths"]["/items"]["get"]["responses"];
    assert_eq!(responses["200"]["description"], "Returns the list of items.");
    assert_eq!(
        responses["200"]["links"]["getItemHeaders"]["operationId"],
        spec["paths"]["/items"]["head"]["operationId"]
    );
    assert_eq!(
        responses["200"]["links"]["getItemHeaders"]["description"],
        "Returns the headers for the list of items."
    );
    for status in ["400", "409", "502"] {
        assert_eq!(responses[status]["links"]["getItems"]["operationId"], "getItems");
    }
    assert!(responses["304"].get("links").is_none());
    assert_eq!(responses["403"]["links"]["headers"]["description"], "Read the response headers.");
    assert_eq!(
        responses["200"]["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/ItemList"
    );
    assert_eq!(
        spec["components"]["schemas"]["ItemList"]["properties"]["items"]["items"]["$ref"],
        "#/components/schemas/Item"
    );
    assert_eq!(responses["304"]["description"], "Unchanged");
    assert_eq!(responses["502"]["description"], "Bad Gateway");
    assert_eq!(
        responses["409"]["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/Item"
    );
    let bad_request = &responses["400"]["content"]["application/json"]["schema"];
    assert_eq!(bad_request["properties"]["error"]["type"], "string");
    assert_eq!(bad_request["properties"]["message"]["type"], "string");
    assert_eq!(responses["400"]["content"]["application/json"]["example"]["error"], "bad_request");
    assert_eq!(
        get_json(&router, "/items").await,
        json!({"error": "bad_request", "message": "Invalid filter"})
    );
}

#[tokio::test]
async fn response_presets_follow_the_envelope_and_preserve_bodyless_and_partial_responses() {
    let router = router(ResponseFormatting::envelopes());
    let spec = get_json(&router, "/docs/openapi.json").await;
    let path = &spec["paths"]["/items"];
    let get = &path["get"]["responses"];
    assert_eq!(
        get["200"]["content"]["application/json"]["schema"]["properties"]["data"]["$ref"],
        "#/components/schemas/ItemList"
    );
    let error = &get["400"]["content"]["application/json"]["schema"]["properties"]["error"];
    assert_eq!(error["properties"]["message"]["type"], "string");
    assert_eq!(error["examples"][0]["error"], "bad_request");
    let forbidden = &get["403"]["content"]["application/json"]["schema"]["properties"]["error"];
    assert_eq!(forbidden["examples"][0]["error"], "item_private");
    assert_eq!(
        get["400"]["content"]["application/json"]["schema"]["properties"]["meta"]["properties"]["status"]
            ["examples"][0],
        400
    );
    let fallback = &get["default"];
    assert_eq!(fallback["description"], "A documented fallback");
    assert_eq!(
        fallback["content"]["application/json"]["schema"]["properties"]["error"]["$ref"],
        "#/components/schemas/Item"
    );
    let actual = get_json(&router, "/items").await;
    assert_eq!(actual["error"]["message"], "Invalid filter");
    assert_eq!(actual["meta"]["status"], 400);
    for (method, status) in [("delete", "204"), ("delete", "205"), ("head", "200"), ("head", "400")]
    {
        assert!(path[method]["responses"][status].get("content").is_none());
    }
    assert!(path["delete"]["responses"]["204"].get("links").is_none());
    assert_eq!(
        path["head"]["responses"]["400"]["links"]["getItemHeaders"]["operationId"],
        "getItemHeaders"
    );
    assert_eq!(
        path["delete"]["responses"]["206"]["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/Item"
    );
}
