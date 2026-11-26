use utoipa::openapi::{
    OpenApi, RefOr, Schema,
    path::Operation,
    schema::{AllOfBuilder, ObjectBuilder, SchemaType},
};

use crate::http::response::{ResponseEnvelopeSchema, ResponseFormatting};

pub(super) fn describe(document: &mut OpenApi, options: &ResponseFormatting) {
    let success = options.success.as_ref().and(options.schemas.success.as_ref());
    let error = options.error.as_ref().and(options.schemas.error.as_ref());
    if success.is_none() && error.is_none() {
        return;
    }

    for path in document.paths.paths.values_mut() {
        let operations = [
            &mut path.get,
            &mut path.put,
            &mut path.post,
            &mut path.delete,
            &mut path.options,
            &mut path.patch,
            &mut path.trace,
        ];
        for operation in operations.into_iter().flatten() {
            describe_operation(operation, success, error);
        }
    }
}

fn describe_operation(
    operation: &mut Operation, success: Option<&ResponseEnvelopeSchema>,
    error: Option<&ResponseEnvelopeSchema>,
) {
    let responses = &mut operation.responses.responses;
    for (status, response) in responses.iter_mut() {
        let envelope = match status.as_str() {
            "204" | "205" | "206" => continue,
            "2XX" => success,
            "4XX" | "5XX" | "default" => error,
            status => match status.parse::<u16>() {
                Ok(200..=299) => success,
                Ok(400..=599) => error,
                _ => None,
            },
        };
        if let Some(envelope) = envelope
            && let RefOr::T(response) = response
            && let Some(RefOr::T(content)) = response.content.get_mut("application/json")
        {
            let mut payload = content.schema.take().unwrap_or_else(any_payload);
            if let Some(example) = content.example.take() {
                match &mut payload {
                    RefOr::T(Schema::Object(schema)) => schema.examples = vec![example],
                    _ => {
                        payload = RefOr::T(Schema::AllOf(
                            AllOfBuilder::new().item(payload).examples([example]).build(),
                        ));
                    }
                }
            }
            content.schema = Some(envelope.wrap(payload, status.parse().ok()));
        }
    }
}

fn any_payload() -> RefOr<Schema> {
    ObjectBuilder::new().schema_type(SchemaType::AnyValue).into()
}
