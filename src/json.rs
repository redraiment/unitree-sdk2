//! JSON number conversions used by the C++ SDK's `AnyNumberCast`.

// C++ accepts every numeric JSON token here, including floats, and casts to the
// destination integer. Its supported platforms narrow integers modulo 2^N.
#[cfg(any(
    feature = "go2",
    feature = "b2",
    feature = "a2",
    feature = "as2",
    feature = "g1",
    feature = "h1",
    feature = "h2",
    feature = "r1"
))]
pub(crate) fn deserialize_cpp_i32<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> std::result::Result<i32, D::Error> {
    let number = <serde_json::Number as serde::Deserialize>::deserialize(deserializer)?;
    if let Some(value) = number.as_i64() {
        return Ok(value as i32);
    }
    if let Some(value) = number.as_u64() {
        return Ok(value as i32);
    }
    let value = number
        .as_f64()
        .expect("JSON number has a numeric representation")
        .trunc();
    // Floating-to-integer conversion outside the target range is undefined in
    // C++; reject it instead of silently inventing a saturating conversion.
    if value < f64::from(i32::MIN) || value > f64::from(i32::MAX) {
        return Err(serde::de::Error::custom(
            "floating-point value is outside int32 range",
        ));
    }
    Ok(value as i32)
}

pub(crate) fn deserialize_cpp_i64<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> std::result::Result<i64, D::Error> {
    let number = <serde_json::Number as serde::Deserialize>::deserialize(deserializer)?;
    if let Some(value) = number.as_i64() {
        return Ok(value);
    }
    if let Some(value) = number.as_u64() {
        return Ok(value as i64);
    }
    let value = number
        .as_f64()
        .expect("JSON number has a numeric representation")
        .trunc();
    // i64::MAX rounds up to 2^63 as f64, so the upper bound is exclusive.
    if !(i64::MIN as f64..-(i64::MIN as f64)).contains(&value) {
        return Err(serde::de::Error::custom(
            "floating-point value is outside int64 range",
        ));
    }
    Ok(value as i64)
}

// A C++ bool destination accepts numeric sources, while numeric destinations
// reject bool sources because AnyNumberCast has no source-bool conversion arm.
pub(crate) fn deserialize_cpp_bool<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> std::result::Result<bool, D::Error> {
    struct Boolean;
    impl serde::de::Visitor<'_> for Boolean {
        type Value = bool;
        fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            formatter.write_str("a boolean or JSON number")
        }
        fn visit_bool<E: serde::de::Error>(self, value: bool) -> Result<bool, E> {
            Ok(value)
        }
        fn visit_i64<E: serde::de::Error>(self, value: i64) -> Result<bool, E> {
            Ok(value != 0)
        }
        fn visit_u64<E: serde::de::Error>(self, value: u64) -> Result<bool, E> {
            Ok(value != 0)
        }
        fn visit_f64<E: serde::de::Error>(self, value: f64) -> Result<bool, E> {
            Ok(value != 0.0)
        }
    }
    deserializer.deserialize_any(Boolean)
}

#[cfg(test)]
mod tests {
    #[cfg(any(
        feature = "go2",
        feature = "b2",
        feature = "a2",
        feature = "as2",
        feature = "g1",
        feature = "h1",
        feature = "h2",
        feature = "r1"
    ))]
    #[derive(Debug, serde::Deserialize)]
    struct Integer32(#[serde(deserialize_with = "super::deserialize_cpp_i32")] i32);

    #[derive(Debug, serde::Deserialize)]
    struct Integer64(#[serde(deserialize_with = "super::deserialize_cpp_i64")] i64);

    #[cfg(any(
        feature = "go2",
        feature = "b2",
        feature = "a2",
        feature = "as2",
        feature = "g1",
        feature = "h1",
        feature = "h2",
        feature = "r1"
    ))]
    #[test]
    fn int32_casts_numeric_tokens_with_cpp_width_and_truncation() {
        for (json, expected) in [
            ("2147483647", i32::MAX),
            ("-2147483648", i32::MIN),
            ("4294967297", 1),
            ("18446744073709551615", -1),
            ("-2.75", -2),
            ("2147483647.9", i32::MAX),
            ("-2147483648.9", i32::MIN),
        ] {
            assert_eq!(serde_json::from_str::<Integer32>(json).unwrap().0, expected);
        }
        for json in ["2147483648.0", "-2147483649.0", "1e40"] {
            assert!(serde_json::from_str::<Integer32>(json).is_err(), "{json}");
        }
    }

    #[test]
    fn int64_preserves_integer_precision_and_excludes_rounded_upper_bound() {
        for (json, expected) in [
            ("9223372036854775807", i64::MAX),
            ("-9223372036854775808", i64::MIN),
            ("18446744073709551615", -1),
            ("-2.75", -2),
            ("-9223372036854775808.0", i64::MIN),
            ("9223372036854774784.0", 9_223_372_036_854_774_784),
        ] {
            assert_eq!(serde_json::from_str::<Integer64>(json).unwrap().0, expected);
        }
        for json in ["9223372036854775808.0", "-9223372036854777856.0", "1e40"] {
            assert!(serde_json::from_str::<Integer64>(json).is_err(), "{json}");
        }
    }

    #[test]
    fn integer_fields_reject_non_numeric_json() {
        for json in ["true", "false", "null", "\"1\"", "[]", "{}"] {
            assert!(serde_json::from_str::<Integer64>(json).is_err(), "{json}");
            #[cfg(any(
                feature = "go2",
                feature = "b2",
                feature = "a2",
                feature = "as2",
                feature = "g1",
                feature = "h1",
                feature = "h2",
                feature = "r1"
            ))]
            assert!(serde_json::from_str::<Integer32>(json).is_err(), "{json}");
        }
    }
    #[test]
    fn bool_accepts_boolean_and_numeric_tokens_only() {
        #[derive(serde::Deserialize)]
        struct Boolean(#[serde(deserialize_with = "super::deserialize_cpp_bool")] bool);
        for (json, expected) in [
            ("true", true),
            ("false", false),
            ("0", false),
            ("-0.0", false),
            ("-0.5", true),
            ("18446744073709551615", true),
        ] {
            assert_eq!(serde_json::from_str::<Boolean>(json).unwrap().0, expected);
        }
        for json in ["null", "\"true\"", "[]", "{}"] {
            assert!(serde_json::from_str::<Boolean>(json).is_err(), "{json}");
        }
    }
}
