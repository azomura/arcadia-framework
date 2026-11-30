use proc_macro2::TokenStream;
use quote::quote;

pub(super) fn example(status: u16, description: &str) -> TokenStream {
    let code = description.replace('\'', "").to_ascii_lowercase();
    let code = code
        .split(|character: char| !character.is_ascii_alphanumeric())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("_");
    let message = match status {
        400 => "The request is invalid. Check the submitted fields and try again.",
        502 => "The server received an invalid response from an upstream service.",
        _ => description,
    };
    quote!(json!({"error": #code, "message": #message}))
}

pub(super) fn lookup(name: &str) -> Option<(u16, &'static str)> {
    Some(match name {
        "Ok" => (200, "OK"),
        "Created" => (201, "Created"),
        "Accepted" => (202, "Accepted"),
        "NonAuthoritativeInformation" => (203, "Non-Authoritative Information"),
        "NoContent" => (204, "No Content"),
        "ResetContent" => (205, "Reset Content"),
        "PartialContent" => (206, "Partial Content"),
        "MultiStatus" => (207, "Multi-Status"),
        "AlreadyReported" => (208, "Already Reported"),
        "ImUsed" => (226, "IM Used"),
        "BadRequest" => (400, "Bad Request"),
        "Unauthorized" => (401, "Unauthorized"),
        "PaymentRequired" => (402, "Payment Required"),
        "Forbidden" => (403, "Forbidden"),
        "NotFound" => (404, "Not Found"),
        "MethodNotAllowed" => (405, "Method Not Allowed"),
        "NotAcceptable" => (406, "Not Acceptable"),
        "ProxyAuthenticationRequired" => (407, "Proxy Authentication Required"),
        "RequestTimeout" => (408, "Request Timeout"),
        "Conflict" => (409, "Conflict"),
        "Gone" => (410, "Gone"),
        "LengthRequired" => (411, "Length Required"),
        "PreconditionFailed" => (412, "Precondition Failed"),
        "ContentTooLarge" | "PayloadTooLarge" => (413, "Content Too Large"),
        "UriTooLong" => (414, "URI Too Long"),
        "UnsupportedMediaType" => (415, "Unsupported Media Type"),
        "RangeNotSatisfiable" => (416, "Range Not Satisfiable"),
        "ExpectationFailed" => (417, "Expectation Failed"),
        "ImATeapot" => (418, "I'm a teapot"),
        "MisdirectedRequest" => (421, "Misdirected Request"),
        "UnprocessableContent" | "UnprocessableEntity" => (422, "Unprocessable Content"),
        "Locked" => (423, "Locked"),
        "FailedDependency" => (424, "Failed Dependency"),
        "TooEarly" => (425, "Too Early"),
        "UpgradeRequired" => (426, "Upgrade Required"),
        "PreconditionRequired" => (428, "Precondition Required"),
        "TooManyRequests" => (429, "Too Many Requests"),
        "RequestHeaderFieldsTooLarge" => (431, "Request Header Fields Too Large"),
        "UnavailableForLegalReasons" => (451, "Unavailable For Legal Reasons"),
        "InternalServerError" => (500, "Internal Server Error"),
        "NotImplemented" => (501, "Not Implemented"),
        "BadGateway" => (502, "Bad Gateway"),
        "ServiceUnavailable" => (503, "Service Unavailable"),
        "GatewayTimeout" => (504, "Gateway Timeout"),
        "HttpVersionNotSupported" => (505, "HTTP Version Not Supported"),
        "VariantAlsoNegotiates" => (506, "Variant Also Negotiates"),
        "InsufficientStorage" => (507, "Insufficient Storage"),
        "LoopDetected" => (508, "Loop Detected"),
        "NotExtended" => (510, "Not Extended"),
        "NetworkAuthenticationRequired" => (511, "Network Authentication Required"),
        _ => return None,
    })
}
