use std::time::Duration;

/// Format server processing time to two decimal places, using milliseconds, seconds, or minutes.
pub fn format_duration(duration: Duration) -> String {
    let millis = duration.as_secs_f64() * 1000.0;
    if millis >= 59_995.0 {
        format!("{:.2} min", millis / 60_000.0)
    } else if millis >= 999.995 {
        format!("{:.2} s", millis / 1000.0)
    } else {
        format!("{millis:.2} ms")
    }
}
