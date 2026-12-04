//! ms-style duration parsing and formatting: strings like `2d`, `1.5h`,
//! `-3m` to milliseconds and back, with long-form formatting and unit
//! round trips. Zero dependencies.
//!
//! ```rust,ignore
//! use ms_guru::{format, parse};
//!
//! assert_eq!(parse("2d"), Some(172_800_000));
//! assert_eq!(format(172_800_000, false), "2d");
//! assert_eq!(format(172_800_000, true), "2 days");
//! ```

/// Разбирает строку длительности в миллисекунды; поддерживает дробные и
/// отрицательные значения, пробелы и все unit-суффиксы.
pub fn parse(text: &str) -> Option<i64> {
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    let (sign, body) = match text.strip_prefix('-') {
        Some(rest) => (-1i64, rest.trim()),
        None => (1, text),
    };
    let mut total = 0f64;
    let mut matched_any = false;
    let mut rest = body;
    while !rest.is_empty() {
        let number_end = rest
            .find(|c: char| !(c.is_ascii_digit() || c == '.'))
            .unwrap_or(rest.len());
        if number_end == 0 {
            return None;
        }
        let number: f64 = rest[..number_end].parse().ok()?;
        rest = &rest[number_end..];
        let unit_end = rest
            .find(|c: char| c.is_ascii_digit() || c == '.' || c == '-' || c == '+')
            .unwrap_or(rest.len());
        let unit = rest[..unit_end].trim().to_ascii_lowercase();
        rest = &rest[unit_end..];
        let factor = match unit.as_str() {
            "" | "ms" | "millisecond" | "milliseconds" => 1.0,
            "s" | "sec" | "secs" | "second" | "seconds" => 1_000.0,
            "m" | "min" | "mins" | "minute" | "minutes" => 60_000.0,
            "h" | "hr" | "hrs" | "hour" | "hours" => 3_600_000.0,
            "d" | "day" | "days" => 86_400_000.0,
            "w" | "week" | "weeks" => 604_800_000.0,
            "y" | "year" | "years" => 31_536_000_000.0,
            _ => return None,
        };
        total += number * factor;
        matched_any = true;
    }
    if !matched_any {
        return None;
    }
    Some((total * sign as f64) as i64)
}

/// Форматирует миллисекунды в короткую форму: самая крупная единица, в
/// которой значение целое, иначе дробное с одним знаком.
pub fn format(milliseconds: i64, long: bool) -> String {
    let negative = milliseconds < 0;
    let magnitude = milliseconds.unsigned_abs();
    let (divisor, short, singular, plural) = UNITS
        .iter()
        .find(|(divisor, _, _, _)| magnitude / divisor >= 1 && magnitude.is_multiple_of(*divisor))
        .unwrap_or(&(1, "ms", "ms", "ms"));
    let value = magnitude / divisor;
    let number = if magnitude.is_multiple_of(*divisor) {
        (magnitude / divisor) as f64
    } else {
        magnitude as f64 / *divisor as f64
    };
    let _ = value;
    let unit = if long {
        let rounded = number.round() as u64;
        if rounded == 1 { *singular } else { *plural }
    } else {
        short
    };
    let mut out = String::new();
    if negative {
        out.push('-');
    }
    let rendered = if number.fract() == 0.0 {
        format!("{}", number as u64)
    } else {
        format!("{number:.1}")
    };
    out.push_str(&rendered);
    if long {
        out.push(' ');
    }
    out.push_str(unit);
    out
}

const UNITS: &[(u64, &str, &str, &str)] = &[
    (31_536_000_000, "y", "year", "years"),
    (604_800_000, "w", "week", "weeks"),
    (86_400_000, "d", "day", "days"),
    (3_600_000, "h", "hour", "hours"),
    (60_000, "m", "minute", "minutes"),
    (1_000, "s", "second", "seconds"),
    (1, "ms", "ms", "ms"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_all_units_and_spaces() {
        assert_eq!(parse("2d"), Some(172_800_000));
        assert_eq!(parse("1.5h"), Some(5_400_000));
        assert_eq!(parse("-3m"), Some(-180_000));
        assert_eq!(parse("1s 500ms"), Some(1_500));
        assert_eq!(parse("2 w"), Some(1_209_600_000));
        assert_eq!(parse("1y"), Some(31_536_000_000));
    }

    #[test]
    fn invalid_inputs_return_none() {
        assert_eq!(parse(""), None);
        assert_eq!(parse("abc"), None);
        assert_eq!(parse("12q"), None);
        assert_eq!(parse("-"), None);
    }

    #[test]
    fn formats_short_and_long() {
        assert_eq!(format(172_800_000, false), "2d");
        assert_eq!(format(172_800_000, true), "2 days");
        assert_eq!(format(3_600_000, true), "1 hour");
        assert_eq!(format(7_200_000, true), "2 hours");
        assert_eq!(format(1_500, false), "1.5s");
        assert_eq!(format(-60_000, false), "-1m");
        assert_eq!(format(500, true), "500 ms");
    }

    #[test]
    fn round_trips() {
        for ms in [500i64, 1_000, 61_000, 3_600_000, -86_400_000] {
            let rendered = format(ms, false);
            assert_eq!(parse(&rendered), Some(ms), "round trip {ms}");
        }
    }
}
