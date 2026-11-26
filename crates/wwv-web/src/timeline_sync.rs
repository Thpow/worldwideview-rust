//! Direct Rust translation of TimelineSync decision logic.

pub const PLAYBACK_REFETCH_THRESHOLD_MS: i64 = 15_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimelineAction {
    None,
    UpdateTimeRange,
    FetchAvailability,
    ClearAvailability,
}

/// Playback time changes trigger plugin range refreshes only after the
/// upstream 15-second recording-frequency threshold.
pub fn should_refresh_for_time_change(last_fetch_ms: i64, current_ms: i64) -> bool {
    (current_ms - last_fetch_ms).abs() > PLAYBACK_REFETCH_THRESHOLD_MS
}

/// Availability is fetched only in playback mode for an enabled plugin with
/// availability support and an API base path; disabling clears it.
pub fn layer_toggle_action(
    playback_mode: bool,
    enabled: bool,
    availability_enabled: bool,
    has_api_base_path: bool,
) -> TimelineAction {
    if !playback_mode {
        return TimelineAction::None;
    }
    if enabled {
        if availability_enabled && has_api_base_path {
            TimelineAction::FetchAvailability
        } else {
            TimelineAction::None
        }
    } else {
        TimelineAction::ClearAvailability
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn playback_refresh_threshold_matches_upstream() {
        assert!(!should_refresh_for_time_change(10_000, 25_000));
        assert!(should_refresh_for_time_change(10_000, 25_001));
        assert!(should_refresh_for_time_change(25_001, 10_000));
    }

    #[test]
    fn layer_toggle_actions_match_upstream() {
        assert_eq!(
            layer_toggle_action(false, true, true, true),
            TimelineAction::None
        );
        assert_eq!(
            layer_toggle_action(true, true, true, true),
            TimelineAction::FetchAvailability
        );
        assert_eq!(
            layer_toggle_action(true, true, false, true),
            TimelineAction::None
        );
        assert_eq!(
            layer_toggle_action(true, false, true, true),
            TimelineAction::ClearAvailability
        );
    }
}
