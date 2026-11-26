use std::collections::HashMap;

use utoipa::openapi::{OpenApi, RefOr};

pub(super) fn describe(document: &mut OpenApi) {
    let mut descriptions = HashMap::new();
    for path in document.paths.paths.values() {
        let operations = [
            &path.get,
            &path.put,
            &path.post,
            &path.delete,
            &path.options,
            &path.head,
            &path.patch,
            &path.trace,
        ];
        for operation in operations.into_iter().flatten() {
            let description = operation
                .description
                .as_ref()
                .filter(|text| !text.is_empty())
                .or(operation.summary.as_ref());
            if let Some(id) = &operation.operation_id
                && let Some(description) = description
            {
                descriptions.insert(id.clone(), description.clone());
            }
        }
    }

    for path in document.paths.paths.values_mut() {
        let operations = [
            &mut path.get,
            &mut path.put,
            &mut path.post,
            &mut path.delete,
            &mut path.options,
            &mut path.head,
            &mut path.patch,
            &mut path.trace,
        ];
        for operation in operations.into_iter().flatten() {
            for response in operation.responses.responses.values_mut() {
                let RefOr::T(response) = response else { continue };
                for link in response.links.values_mut() {
                    if let RefOr::T(link) = link
                        && link.description.is_empty()
                        && let Some(description) = descriptions.get(&link.operation_id)
                    {
                        link.description.clone_from(description);
                    }
                }
            }
        }
    }
}
