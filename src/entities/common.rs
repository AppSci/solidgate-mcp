//! Common types used across Solidgate API entities

use chrono::{DateTime, NaiveDateTime, Utc};
#[cfg(test)]
use chrono::{Datelike, Timelike};
use serde::{Deserialize, Serialize};

/// Currency code
/// 
/// Common currencies supported by Solidgate. Uses uppercase 3-letter ISO codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Currency {
    Usd,
    Eur,
    Gbp,
    Inr,
    Aud,
    Cad,
    Chf,
    Jpy,
    Nzd,
    Sek,
    Nok,
    Dkk,
    Pln,
    Czk,
    Huf,
    Ron,
    Bgn,
    Hrk,
    Rub,
    Uah,
    Brl,
    Mxn,
    Sgd,
    Hkd,
    Krw,
    Twd,
    Thb,
    Myr,
    Php,
    Idr,
    Vnd,
    Zar,
    Ils,
    Aed,
    Sar,
    Qar,
    Kwd,
    Bhd,
    Omr,
    Egp,
    Ngn,
    Kes,
    Ghs,
    Tzs,
    Ugx,
    Clp,
    Cop,
    Pen,
    Ars,
    /// Catch-all for unknown currencies
    #[serde(other)]
    Other,
}

/// Amount in minor currency units (cents)
pub type Amount = i64;

/// Platform type for payment
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Platform {
    Web,
    #[serde(rename = "MOB")]
    Mobile,
    #[serde(rename = "APP")]
    Application,
}

/// Solidgate timestamp wrapper
///
/// Handles both Unix timestamps and datetime strings from the API.
/// - Deserializes from: Unix timestamp (i64) OR datetime string ("2026-01-21 13:15:36")
/// - Serializes to: Unix timestamp (for outgoing requests)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SolidTime(pub DateTime<Utc>);

impl SolidTime {
    pub fn now() -> Self {
        Self(Utc::now())
    }

    pub fn from_timestamp(secs: i64) -> Option<Self> {
        DateTime::from_timestamp(secs, 0).map(Self)
    }
}

impl From<DateTime<Utc>> for SolidTime {
    fn from(dt: DateTime<Utc>) -> Self {
        Self(dt)
    }
}

impl From<SolidTime> for DateTime<Utc> {
    fn from(st: SolidTime) -> Self {
        st.0
    }
}

impl Serialize for SolidTime {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        // Always serialize as Unix timestamp for outgoing requests
        serializer.serialize_i64(self.0.timestamp())
    }
}

impl<'de> Deserialize<'de> for SolidTime {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        use serde::de::{self, Visitor};

        struct SolidTimeVisitor;

        impl<'de> Visitor<'de> for SolidTimeVisitor {
            type Value = SolidTime;

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("a unix timestamp or datetime string")
            }

            fn visit_i64<E>(self, value: i64) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                DateTime::from_timestamp(value, 0)
                    .map(SolidTime)
                    .ok_or_else(|| de::Error::custom(format!("invalid timestamp: {}", value)))
            }

            fn visit_u64<E>(self, value: u64) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                self.visit_i64(value as i64)
            }

            fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                // Try parsing as Unix timestamp string first
                if let Ok(ts) = value.parse::<i64>() {
                    return self.visit_i64(ts);
                }

                // Try common datetime formats
                // Format: "2026-01-21 13:15:36"
                if let Ok(naive) = NaiveDateTime::parse_from_str(value, "%Y-%m-%d %H:%M:%S") {
                    return Ok(SolidTime(naive.and_utc()));
                }

                // Format: "2026-01-21T13:15:36"
                if let Ok(naive) = NaiveDateTime::parse_from_str(value, "%Y-%m-%dT%H:%M:%S") {
                    return Ok(SolidTime(naive.and_utc()));
                }

                // Format: "2026-01-21T13:15:36Z"
                if let Ok(dt) = DateTime::parse_from_rfc3339(value) {
                    return Ok(SolidTime(dt.with_timezone(&Utc)));
                }

                // Format: "2026-01-21"
                if let Ok(naive) = NaiveDateTime::parse_from_str(
                    &format!("{} 00:00:00", value),
                    "%Y-%m-%d %H:%M:%S",
                ) {
                    return Ok(SolidTime(naive.and_utc()));
                }

                Err(de::Error::custom(format!(
                    "unrecognized datetime format: {}",
                    value
                )))
            }
        }

        deserializer.deserialize_any(SolidTimeVisitor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_currency_serialization() {
        let usd = Currency::Usd;
        let json = serde_json::to_string(&usd).unwrap();
        assert_eq!(json, r#""USD""#);

        let eur = Currency::Eur;
        let json = serde_json::to_string(&eur).unwrap();
        assert_eq!(json, r#""EUR""#);
    }

    #[test]
    fn test_currency_deserialization() {
        let usd: Currency = serde_json::from_str(r#""USD""#).unwrap();
        assert_eq!(usd, Currency::Usd);

        let eur: Currency = serde_json::from_str(r#""EUR""#).unwrap();
        assert_eq!(eur, Currency::Eur);
    }

    #[test]
    fn test_platform_serialization() {
        let web = Platform::Web;
        let json = serde_json::to_string(&web).unwrap();
        assert_eq!(json, r#""WEB""#);

        let mobile = Platform::Mobile;
        let json = serde_json::to_string(&mobile).unwrap();
        assert_eq!(json, r#""MOB""#);
    }

    #[test]
    fn test_solid_time_serialization() {
        let dt = DateTime::from_timestamp(1609459200, 0).unwrap(); // 2021-01-01 00:00:00 UTC
        let st = SolidTime(dt);
        let json = serde_json::to_string(&st).unwrap();
        assert_eq!(json, "1609459200");
    }

    #[test]
    fn test_solid_time_deserialization() {
        let st: SolidTime = serde_json::from_str("1609459200").unwrap();
        let expected = DateTime::from_timestamp(1609459200, 0).unwrap();
        assert_eq!(st.0, expected);
    }

    #[test]
    fn test_solid_time_deserialization_from_string_timestamp() {
        let st: SolidTime = serde_json::from_str(r#""1609459200""#).unwrap();
        let expected = DateTime::from_timestamp(1609459200, 0).unwrap();
        assert_eq!(st.0, expected);
    }

    #[test]
    fn test_solid_time_deserialization_from_datetime_string() {
        // Format: "2026-01-21 13:15:36"
        let st: SolidTime = serde_json::from_str(r#""2026-01-21 13:15:36""#).unwrap();
        assert_eq!(st.0.year(), 2026);
        assert_eq!(st.0.month(), 1);
        assert_eq!(st.0.day(), 21);
        assert_eq!(st.0.hour(), 13);
        assert_eq!(st.0.minute(), 15);
        assert_eq!(st.0.second(), 36);
    }

    #[test]
    fn test_solid_time_deserialization_from_iso_string() {
        // Format: "2026-01-21T13:15:36"
        let st: SolidTime = serde_json::from_str(r#""2026-01-21T13:15:36""#).unwrap();
        assert_eq!(st.0.year(), 2026);
        assert_eq!(st.0.month(), 1);
        assert_eq!(st.0.day(), 21);
    }

    #[test]
    fn test_solid_time_deserialization_from_rfc3339() {
        // Format: "2026-01-21T13:15:36Z"
        let st: SolidTime = serde_json::from_str(r#""2026-01-21T13:15:36Z""#).unwrap();
        assert_eq!(st.0.year(), 2026);
        assert_eq!(st.0.month(), 1);
        assert_eq!(st.0.day(), 21);
    }

    #[test]
    fn test_solid_time_deserialization_from_date_only() {
        // Format: "2026-01-21"
        let st: SolidTime = serde_json::from_str(r#""2026-01-21""#).unwrap();
        assert_eq!(st.0.year(), 2026);
        assert_eq!(st.0.month(), 1);
        assert_eq!(st.0.day(), 21);
        assert_eq!(st.0.hour(), 0);
        assert_eq!(st.0.minute(), 0);
    }

    #[test]
    fn test_solid_time_from_timestamp() {
        let st = SolidTime::from_timestamp(1609459200).unwrap();
        let expected = DateTime::from_timestamp(1609459200, 0).unwrap();
        assert_eq!(st.0, expected);
    }
}
