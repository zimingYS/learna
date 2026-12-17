use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AvailabilityDay {
    /// 0 = Monday ... 6 = Sunday.
    pub weekday: i16,
    pub minutes: i16,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AvailabilityResponse {
    /// False until the account has saved any weekly availability.
    pub configured: bool,
    pub days: Vec<AvailabilityDay>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateAvailabilityRequest {
    pub days: Option<Vec<AvailabilityDayInput>>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AvailabilityDayInput {
    pub weekday: Option<i16>,
    pub minutes: Option<i16>,
}
