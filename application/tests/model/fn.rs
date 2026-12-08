use super::*;

#[derive(Clone, Default)]
struct FailingSerialize;

impl Serialize for FailingSerialize {
    fn serialize<S>(&self, _serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        Err(ser::Error::custom("forced serialization error"))
    }
}

#[test]
fn test_api_response_status_numeric_codes() {
    let cases: [(ApiResponseStatus, i32); 11] = [
        (ApiResponseStatus::Success, 200),
        (ApiResponseStatus::InvalidRequest, 400),
        (ApiResponseStatus::Unauthorized, 401),
        (ApiResponseStatus::Forbidden, 403),
        (ApiResponseStatus::ResourceNotFound, 404),
        (ApiResponseStatus::DatabaseError, 500),
        (ApiResponseStatus::BusinessLogicError, 500),
        (ApiResponseStatus::InternalServerError, 500),
        (ApiResponseStatus::ExternalServiceError, 502),
        (ApiResponseStatus::RateLimitExceeded, 429),
        (ApiResponseStatus::RequestTimeout, 408),
    ];
    for (status, expected_code) in cases {
        let code: i32 = i32::from(status);
        assert_eq!(code, expected_code);
    }
}

#[test]
fn test_api_response_status_display_messages() {
    let cases: [(ApiResponseStatus, &str); 11] = [
        (ApiResponseStatus::Success, RESPONSE_STATUS_SUCCESS),
        (
            ApiResponseStatus::InvalidRequest,
            RESPONSE_STATUS_INVALID_REQUEST,
        ),
        (
            ApiResponseStatus::Unauthorized,
            RESPONSE_STATUS_UNAUTHORIZED,
        ),
        (ApiResponseStatus::Forbidden, RESPONSE_STATUS_FORBIDDEN),
        (
            ApiResponseStatus::ResourceNotFound,
            RESPONSE_STATUS_RESOURCE_NOT_FOUND,
        ),
        (
            ApiResponseStatus::DatabaseError,
            RESPONSE_STATUS_DATABASE_ERROR,
        ),
        (
            ApiResponseStatus::BusinessLogicError,
            RESPONSE_STATUS_BUSINESS_LOGIC_ERROR,
        ),
        (
            ApiResponseStatus::InternalServerError,
            RESPONSE_STATUS_INTERNAL_SERVER_ERROR,
        ),
        (
            ApiResponseStatus::ExternalServiceError,
            RESPONSE_STATUS_EXTERNAL_SERVICE_ERROR,
        ),
        (
            ApiResponseStatus::RateLimitExceeded,
            RESPONSE_STATUS_RATE_LIMIT_EXCEEDED,
        ),
        (
            ApiResponseStatus::RequestTimeout,
            RESPONSE_STATUS_REQUEST_TIMEOUT,
        ),
    ];
    for (status, expected_message) in cases {
        let text: String = status.to_string();
        assert_eq!(text.as_str(), expected_message);
    }
}

#[test]
fn test_api_response_new_and_json_serialization() {
    let response: ApiResponse<String> =
        ApiResponse::new(ApiResponseStatus::Success, String::from("ok-payload"));
    assert_eq!(response.get_code(), 200);
    assert_eq!(response.get_message().as_str(), RESPONSE_STATUS_SUCCESS);
    assert_eq!(response.get_data().as_str(), "ok-payload");
    assert!(response.get_timestamp().unwrap_or_default() > 0);
    let json_text: String = response.try_to_json_string().expect("valid json string");
    assert_eq!(json_text, response.to_json_string());
    assert!(json_text.contains("\"code\":200"));
    assert!(json_text.contains("\"message\":\"Success\""));
    assert!(json_text.contains("\"data\":\"ok-payload\""));
    let json_bytes: Vec<u8> = response.try_to_json_bytes().expect("valid json bytes");
    assert_eq!(json_bytes, response.to_json_bytes());
    assert_eq!(json_bytes, json_text.as_bytes());
}

#[test]
fn test_api_response_default_skips_none_fields() {
    let response: ApiResponse<String> = ApiResponse::default();
    let json_text: String = response.to_json_string();
    assert!(!json_text.contains("\"data\""));
    assert!(!json_text.contains("\"timestamp\""));
}

#[test]
fn test_api_response_serialization_error_fallbacks() {
    let response: ApiResponse<FailingSerialize> =
        ApiResponse::new(ApiResponseStatus::InternalServerError, FailingSerialize);
    assert!(response.try_to_json_string().is_err());
    assert!(response.to_json_string().is_empty());
    assert!(response.try_to_json_bytes().is_err());
    assert!(response.to_json_bytes().is_empty());
}
