//! Azzuro — Rust parsing library for the ZCS Azzurro Portal API.
//!
//! Provides request builders and response types for the three API endpoints:
//! [`historicData`](HistoricRequest), [`realtimeData`](RealtimeRequest), and
//! [`deviceAlarm`](DeviceAlarmRequest).
//!
//! This crate handles JSON serialization/deserialization only.
//! HTTP transport (POST to `https://third.zcsazzurroportal.com:19003/` with
//! `Authorization: Zcs <token>`) is left to the caller.

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::HashMap;

// ---------------------------------------------------------------------------
// Serialization helpers for the comma-separated thingKey field
// ---------------------------------------------------------------------------

fn serialize_thing_keys<S: Serializer>(keys: &[String], s: S) -> Result<S::Ok, S::Error> {
    s.serialize_str(&keys.join(", "))
}

fn deserialize_thing_keys<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<String>, D::Error> {
    let s = String::deserialize(d)?;
    Ok(s.split(',')
        .map(|k| k.trim().to_owned())
        .filter(|k| !k.is_empty())
        .collect())
}

// ---------------------------------------------------------------------------
// RequiredValues
// ---------------------------------------------------------------------------

/// Selects which measurement fields to include in the response.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum RequiredValues {
    /// Request all available fields (serialized as `"*"`).
    #[default]
    All,
    /// Request a specific subset of named fields.
    Fields(Vec<String>),
}

impl Serialize for RequiredValues {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            RequiredValues::All => s.serialize_str("*"),
            RequiredValues::Fields(fields) => s.serialize_str(&fields.join(", ")),
        }
    }
}

impl<'de> Deserialize<'de> for RequiredValues {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        if s.trim() == "*" {
            Ok(RequiredValues::All)
        } else {
            Ok(RequiredValues::Fields(
                s.split(',')
                    .map(|f| f.trim().to_owned())
                    .filter(|f| !f.is_empty())
                    .collect(),
            ))
        }
    }
}

// ---------------------------------------------------------------------------
// historicData
// ---------------------------------------------------------------------------

/// Top-level POST body for a `historicData` request.
#[derive(Debug, Serialize, Deserialize)]
pub struct HistoricRequest {
    #[serde(rename = "historicData")]
    pub historic_data: HistoricCommand,
}

impl HistoricRequest {
    /// Request all available fields for `thing_keys` over the given 24-hour window.
    ///
    /// `start` / `end` must be ISO 8601 strings, e.g. `"2021-09-15T00:00:00.000Z"`.
    pub fn new(thing_keys: Vec<String>, start: impl Into<String>, end: impl Into<String>) -> Self {
        Self {
            historic_data: HistoricCommand {
                command: "historicData".to_owned(),
                params: HistoricParams {
                    thing_keys,
                    required_values: RequiredValues::All,
                    start: start.into(),
                    end: end.into(),
                },
            },
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct HistoricCommand {
    pub command: String,
    pub params: HistoricParams,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct HistoricParams {
    #[serde(
        rename = "thingKey",
        serialize_with = "serialize_thing_keys",
        deserialize_with = "deserialize_thing_keys"
    )]
    pub thing_keys: Vec<String>,
    #[serde(rename = "requiredValues")]
    pub required_values: RequiredValues,
    /// ISO 8601 start of the query window.
    pub start: String,
    /// ISO 8601 end of the query window (max 24 h after `start`).
    pub end: String,
}

/// Top-level response body for a `historicData` request.
#[derive(Debug, Serialize, Deserialize)]
pub struct HistoricResponse {
    #[serde(rename = "historicData")]
    pub historic_data: HistoricResult,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct HistoricResult {
    pub params: HistoricResultParams,
    pub success: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct HistoricResultParams {
    /// One entry per requested device. Each map has a single key: the device's `thingKey`.
    pub value: Vec<HashMap<String, HistoricDeviceData>>,
}

/// Time-series measurements for a single device over the queried window.
///
/// All numeric series share the same index as `ts`.
/// Fields not supported by the device type are `None`.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct HistoricDeviceData {
    /// ISO 8601 timestamps, one per sample.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ts: Option<Vec<String>>,

    #[serde(rename = "batteryCycletime", skip_serializing_if = "Option::is_none")]
    pub battery_cycletime: Option<Vec<f64>>,
    #[serde(rename = "batterySoC", skip_serializing_if = "Option::is_none")]
    pub battery_soc: Option<Vec<f64>>,
    #[serde(rename = "batteryCycletime2", skip_serializing_if = "Option::is_none")]
    pub battery_cycletime2: Option<Vec<f64>>,
    #[serde(rename = "batterySoC2", skip_serializing_if = "Option::is_none")]
    pub battery_soc2: Option<Vec<f64>>,

    #[serde(rename = "powerCharging", skip_serializing_if = "Option::is_none")]
    pub power_charging: Option<Vec<f64>>,
    #[serde(rename = "powerDischarging", skip_serializing_if = "Option::is_none")]
    pub power_discharging: Option<Vec<f64>>,
    #[serde(rename = "powerExporting", skip_serializing_if = "Option::is_none")]
    pub power_exporting: Option<Vec<f64>>,
    #[serde(rename = "powerImporting", skip_serializing_if = "Option::is_none")]
    pub power_importing: Option<Vec<f64>>,
    #[serde(rename = "powerConsuming", skip_serializing_if = "Option::is_none")]
    pub power_consuming: Option<Vec<f64>>,
    #[serde(rename = "powerAutoconsuming", skip_serializing_if = "Option::is_none")]
    pub power_autoconsuming: Option<Vec<f64>>,
    #[serde(rename = "powerGenerating", skip_serializing_if = "Option::is_none")]
    pub power_generating: Option<Vec<f64>>,
    #[serde(rename = "powerDC", skip_serializing_if = "Option::is_none")]
    pub power_dc: Option<Vec<f64>>,
    #[serde(rename = "currentDC", skip_serializing_if = "Option::is_none")]
    pub current_dc: Option<Vec<f64>>,
    #[serde(rename = "voltageDC", skip_serializing_if = "Option::is_none")]
    pub voltage_dc: Option<Vec<f64>>,
    #[serde(rename = "temperature", skip_serializing_if = "Option::is_none")]
    pub temperature: Option<Vec<f64>>,

    #[serde(rename = "energyCharging", skip_serializing_if = "Option::is_none")]
    pub energy_charging: Option<Vec<f64>>,
    #[serde(rename = "energyDischarging", skip_serializing_if = "Option::is_none")]
    pub energy_discharging: Option<Vec<f64>>,
    #[serde(rename = "energyExporting", skip_serializing_if = "Option::is_none")]
    pub energy_exporting: Option<Vec<f64>>,
    #[serde(rename = "energyImporting", skip_serializing_if = "Option::is_none")]
    pub energy_importing: Option<Vec<f64>>,
    #[serde(rename = "energyConsuming", skip_serializing_if = "Option::is_none")]
    pub energy_consuming: Option<Vec<f64>>,
    #[serde(rename = "energyAutoconsuming", skip_serializing_if = "Option::is_none")]
    pub energy_autoconsuming: Option<Vec<f64>>,
    #[serde(rename = "energyGenerating", skip_serializing_if = "Option::is_none")]
    pub energy_generating: Option<Vec<f64>>,

    #[serde(rename = "energyChargingTotal", skip_serializing_if = "Option::is_none")]
    pub energy_charging_total: Option<Vec<f64>>,
    #[serde(rename = "energyDischargingTotal", skip_serializing_if = "Option::is_none")]
    pub energy_discharging_total: Option<Vec<f64>>,
    #[serde(rename = "energyExportingTotal", skip_serializing_if = "Option::is_none")]
    pub energy_exporting_total: Option<Vec<f64>>,
    #[serde(rename = "energyImportingTotal", skip_serializing_if = "Option::is_none")]
    pub energy_importing_total: Option<Vec<f64>>,
    #[serde(rename = "energyConsumingTotal", skip_serializing_if = "Option::is_none")]
    pub energy_consuming_total: Option<Vec<f64>>,
    #[serde(rename = "energyGeneratingTotal", skip_serializing_if = "Option::is_none")]
    pub energy_generating_total: Option<Vec<f64>>,
}

// ---------------------------------------------------------------------------
// realtimeData
// ---------------------------------------------------------------------------

/// Top-level POST body for a `realtimeData` request.
#[derive(Debug, Serialize, Deserialize)]
pub struct RealtimeRequest {
    #[serde(rename = "realtimeData")]
    pub realtime_data: RealtimeCommand,
}

impl RealtimeRequest {
    /// Request all available realtime fields for the given devices.
    pub fn new(thing_keys: Vec<String>) -> Self {
        Self {
            realtime_data: RealtimeCommand {
                command: "realtimeData".to_owned(),
                params: RealtimeParams {
                    thing_keys,
                    required_values: RequiredValues::All,
                },
            },
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RealtimeCommand {
    pub command: String,
    pub params: RealtimeParams,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RealtimeParams {
    #[serde(
        rename = "thingKey",
        serialize_with = "serialize_thing_keys",
        deserialize_with = "deserialize_thing_keys"
    )]
    pub thing_keys: Vec<String>,
    #[serde(rename = "requiredValues")]
    pub required_values: RequiredValues,
}

/// Top-level response body for a `realtimeData` request.
#[derive(Debug, Serialize, Deserialize)]
pub struct RealtimeResponse {
    #[serde(rename = "realtimeData")]
    pub realtime_data: RealtimeResult,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RealtimeResult {
    pub params: RealtimeResultParams,
    pub success: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RealtimeResultParams {
    /// One entry per requested device. Each map has a single key: the device's `thingKey`.
    pub value: Vec<HashMap<String, RealtimeDeviceData>>,
}

/// Latest snapshot measurements for a single device.
///
/// Fields not supported by the device type are `None`.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct RealtimeDeviceData {
    /// ISO 8601 timestamp of the last received packet.
    #[serde(rename = "lastUpdate", skip_serializing_if = "Option::is_none")]
    pub last_update: Option<String>,
    /// ISO 8601 timestamp of the first packet ever received.
    #[serde(rename = "thingFind", skip_serializing_if = "Option::is_none")]
    pub thing_find: Option<String>,

    #[serde(rename = "batteryCycletime", skip_serializing_if = "Option::is_none")]
    pub battery_cycletime: Option<f64>,
    #[serde(rename = "batterySoC", skip_serializing_if = "Option::is_none")]
    pub battery_soc: Option<f64>,
    #[serde(rename = "batteryCycletime2", skip_serializing_if = "Option::is_none")]
    pub battery_cycletime2: Option<f64>,
    #[serde(rename = "batterySoC2", skip_serializing_if = "Option::is_none")]
    pub battery_soc2: Option<f64>,

    #[serde(rename = "powerCharging", skip_serializing_if = "Option::is_none")]
    pub power_charging: Option<f64>,
    #[serde(rename = "powerDischarging", skip_serializing_if = "Option::is_none")]
    pub power_discharging: Option<f64>,
    #[serde(rename = "powerExporting", skip_serializing_if = "Option::is_none")]
    pub power_exporting: Option<f64>,
    #[serde(rename = "powerImporting", skip_serializing_if = "Option::is_none")]
    pub power_importing: Option<f64>,
    #[serde(rename = "powerConsuming", skip_serializing_if = "Option::is_none")]
    pub power_consuming: Option<f64>,
    #[serde(rename = "powerAutoconsuming", skip_serializing_if = "Option::is_none")]
    pub power_autoconsuming: Option<f64>,
    #[serde(rename = "powerGenerating", skip_serializing_if = "Option::is_none")]
    pub power_generating: Option<f64>,

    #[serde(rename = "energyCharging", skip_serializing_if = "Option::is_none")]
    pub energy_charging: Option<f64>,
    #[serde(rename = "energyDischarging", skip_serializing_if = "Option::is_none")]
    pub energy_discharging: Option<f64>,
    #[serde(rename = "energyExporting", skip_serializing_if = "Option::is_none")]
    pub energy_exporting: Option<f64>,
    #[serde(rename = "energyImporting", skip_serializing_if = "Option::is_none")]
    pub energy_importing: Option<f64>,
    #[serde(rename = "energyConsuming", skip_serializing_if = "Option::is_none")]
    pub energy_consuming: Option<f64>,
    #[serde(rename = "energyAutoconsuming", skip_serializing_if = "Option::is_none")]
    pub energy_autoconsuming: Option<f64>,
    #[serde(rename = "energyGenerating", skip_serializing_if = "Option::is_none")]
    pub energy_generating: Option<f64>,

    #[serde(rename = "energyChargingTotal", skip_serializing_if = "Option::is_none")]
    pub energy_charging_total: Option<f64>,
    #[serde(rename = "energyDischargingTotal", skip_serializing_if = "Option::is_none")]
    pub energy_discharging_total: Option<f64>,
    #[serde(rename = "energyExportingTotal", skip_serializing_if = "Option::is_none")]
    pub energy_exporting_total: Option<f64>,
    #[serde(rename = "energyImportingTotal", skip_serializing_if = "Option::is_none")]
    pub energy_importing_total: Option<f64>,
    #[serde(rename = "energyConsumingTotal", skip_serializing_if = "Option::is_none")]
    pub energy_consuming_total: Option<f64>,
    #[serde(rename = "energyAutoconsumingTotal", skip_serializing_if = "Option::is_none")]
    pub energy_autoconsuming_total: Option<f64>,
    #[serde(rename = "energyGeneratingTotal", skip_serializing_if = "Option::is_none")]
    pub energy_generating_total: Option<f64>,
}

// ---------------------------------------------------------------------------
// deviceAlarm
// ---------------------------------------------------------------------------

/// Top-level POST body for a `deviceAlarm` request.
#[derive(Debug, Serialize, Deserialize)]
pub struct DeviceAlarmRequest {
    #[serde(rename = "deviceAlarm")]
    pub device_alarm: DeviceAlarmCommand,
}

impl DeviceAlarmRequest {
    /// Request all alarm fields for the given devices.
    pub fn new(thing_keys: Vec<String>) -> Self {
        Self {
            device_alarm: DeviceAlarmCommand {
                command: "deviceAlarm".to_owned(),
                params: DeviceAlarmParams {
                    thing_keys,
                    required_values: RequiredValues::All,
                },
            },
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DeviceAlarmCommand {
    pub command: String,
    pub params: DeviceAlarmParams,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DeviceAlarmParams {
    #[serde(
        rename = "thingKey",
        serialize_with = "serialize_thing_keys",
        deserialize_with = "deserialize_thing_keys"
    )]
    pub thing_keys: Vec<String>,
    #[serde(rename = "requiredValues")]
    pub required_values: RequiredValues,
}

/// Top-level response body for a `deviceAlarm` request.
#[derive(Debug, Serialize, Deserialize)]
pub struct DeviceAlarmResponse {
    #[serde(rename = "deviceAlarm")]
    pub device_alarm: DeviceAlarmResult,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DeviceAlarmResult {
    pub params: DeviceAlarmResultParams,
    pub success: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DeviceAlarmResultParams {
    /// One entry per requested device. Each map has a single key: the device's `thingKey`.
    pub value: Vec<HashMap<String, DeviceAlarmData>>,
}

/// Alarm status for a single device.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct DeviceAlarmData {
    /// Active alarm IDs. An empty list means no active alarms.
    #[serde(rename = "deviceAlarm", skip_serializing_if = "Option::is_none")]
    pub device_alarm: Option<Vec<u32>>,
    /// ISO 8601 timestamp of the last received packet.
    #[serde(rename = "lastUpdate", skip_serializing_if = "Option::is_none")]
    pub last_update: Option<String>,
}
