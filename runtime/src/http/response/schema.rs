use serde_json::Value;
use utoipa::openapi::{
    RefOr, Schema,
    schema::{AllOfBuilder, ObjectBuilder, Type},
};

/// OpenAPI description of the global JSON response format.
#[derive(Default)]
pub struct ResponseSchemas {
    pub success: Option<ResponseEnvelopeSchema>,
    pub error: Option<ResponseEnvelopeSchema>,
}

impl ResponseSchemas {
    pub fn envelopes() -> Self {
        let metadata = default_metadata();
        Self {
            success: Some(ResponseEnvelopeSchema::nested("data", "meta", metadata.clone())),
            error: Some(ResponseEnvelopeSchema::nested("error", "meta", metadata)),
        }
    }
}

/// Describes how a formatter combines a documented payload with request metadata.
pub struct ResponseEnvelopeSchema {
    payload_key: String,
    metadata_key: Option<String>,
    metadata: RefOr<Schema>,
}

impl ResponseEnvelopeSchema {
    pub fn flattened(payload_key: impl Into<String>, metadata: impl Into<RefOr<Schema>>) -> Self {
        Self { payload_key: payload_key.into(), metadata_key: None, metadata: metadata.into() }
    }

    pub fn nested(
        payload_key: impl Into<String>, metadata_key: impl Into<String>,
        metadata: impl Into<RefOr<Schema>>,
    ) -> Self {
        Self {
            payload_key: payload_key.into(),
            metadata_key: Some(metadata_key.into()),
            metadata: metadata.into(),
        }
    }

    pub(crate) fn wrap(&self, payload: RefOr<Schema>, status: Option<u16>) -> RefOr<Schema> {
        let fields =
            ObjectBuilder::new().property(&self.payload_key, payload).required(&self.payload_key);
        let mut metadata = self.metadata.clone();
        if let Some(status) = status
            && let RefOr::T(Schema::Object(metadata)) = &mut metadata
            && let Some(RefOr::T(Schema::Object(field))) = metadata.properties.get_mut("status")
        {
            field.examples = vec![Value::from(status)];
        }
        match &self.metadata_key {
            Some(key) => fields.property(key, metadata).required(key).into(),
            None => {
                RefOr::T(Schema::AllOf(AllOfBuilder::new().item(metadata).item(fields).build()))
            }
        }
    }
}

fn default_metadata() -> RefOr<Schema> {
    let mut metadata = ObjectBuilder::new()
        .property("status", ObjectBuilder::new().schema_type(Type::Integer))
        .required("status");
    for field in ["duration", "method", "path", "requestId", "clientIp", "language"] {
        metadata = metadata.property(field, ObjectBuilder::new().schema_type(Type::String));
    }
    metadata.required("duration").required("method").required("path").into()
}
