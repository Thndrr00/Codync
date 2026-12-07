//! Rate caps and stable refusal codes for simulator power (agentes.chat ADR 0042).

pub const LIMIT: u64 = 20;
pub const WINDOW_MS: i64 = 600_000;

pub fn allowed(attempts_in_window: u64) -> bool {
    attempts_in_window < LIMIT
}

pub fn is_simulator(kind: &str) -> bool {
    kind == "simulator"
}

/// Checked in order so a real device is never offered a simulator operation.
pub fn refusal(protocol_ok: bool, simulator: bool, tool_missing: bool, busy: bool) -> Option<&'static str> {
    if !protocol_ok {
        Some("machine.outdated")
    } else if !simulator {
        Some("device.not_simulator")
    } else if tool_missing {
        Some("device.power_tool_missing")
    } else if busy {
        Some("device.power_busy")
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn twenty_starts_per_ten_minutes_is_the_cap() {
        assert!(allowed(19));
        assert!(!allowed(20));
    }

    #[test]
    fn a_real_device_is_refused_before_any_tool_check() {
        assert_eq!(refusal(true, false, false, false), Some("device.not_simulator"));
        assert_eq!(refusal(false, false, false, false), Some("machine.outdated"));
    }

    #[test]
    fn a_missing_tool_or_busy_simulator_has_its_own_code() {
        assert_eq!(refusal(true, true, true, false), Some("device.power_tool_missing"));
        assert_eq!(refusal(true, true, false, true), Some("device.power_busy"));
        assert_eq!(refusal(true, true, false, false), None);
    }
}
