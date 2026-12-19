// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

use sigmaos_timeshift::snapshot_schedule::{RetentionPolicy, SnapshotFrequency};

#[test]
fn snapshot_frequency_intervals_match_expected_seconds() {
    // Arrange & Act & Assert
    assert_eq!(SnapshotFrequency::Hourly.interval_seconds(), 3600);
    assert_eq!(SnapshotFrequency::Daily.interval_seconds(), 86400);
    assert_eq!(SnapshotFrequency::Weekly.interval_seconds(), 604800);
    assert!(RetentionPolicy::default().max_daily > 0);
}
