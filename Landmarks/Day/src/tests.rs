//! Exercise the same licensed fixtures as the app in a headless test binary.
use super::*;
use day::datetime::DayDate;

#[test]
fn the_sample_groups_twelve_distinct_places_in_source_order() {
    let ids = landmarks().iter().map(|l| l.id).collect::<HashSet<_>>();
    assert_eq!(ids.len(), 12);
    for (category, count) in [
        (Category::Lakes, 6),
        (Category::Mountains, 3),
        (Category::Rivers, 3),
    ] {
        assert_eq!(
            landmarks()
                .iter()
                .filter(|l| l.category == category)
                .count(),
            count
        );
    }
    assert_eq!(
        landmarks()
            .iter()
            .filter(|l| l.is_featured)
            .map(|l| l.id.0)
            .collect::<Vec<_>>(),
        [1001, 1004, 1007]
    );
    for l in landmarks() {
        assert_eq!(Id::from_key(&l.id.key()), Some(l.id));
        assert_eq!(l.id.title(), l.name);
        assert_ne!(l.is_featured, l.banner() == l.photo());
        assert!(l.coordinates.latitude.abs() < 90. && l.coordinates.longitude.abs() < 180.);
    }
    assert_eq!(Id::from_key("0"), None);
    assert_eq!(Id::from_key("unknown"), None);
}
#[test]
fn toggling_a_filtered_landmark_keeps_its_original_id() {
    let mut saved = defaults();
    assert_eq!(filtered(true, &saved), [Id(1001), Id(1003), Id(1004)]);
    let selected = filtered(true, &saved)[1];
    toggle_id(&mut saved, selected);
    assert_eq!(filtered(true, &saved), [Id(1001), Id(1004)]);
    assert_eq!(filtered(false, &saved)[2], selected);
    toggle_id(&mut saved, Id(1002));
    assert_eq!(filtered(true, &saved), [Id(1001), Id(1002), Id(1004)]);
}
#[test]
fn consecutive_swipes_wrap_at_both_ends() {
    let count = landmarks().iter().filter(|l| l.is_featured).count();
    assert_eq!(featured::order(0, count), [2, 0, 1]);
    assert_eq!(featured::order(1, count), [0, 1, 2]);
    assert_eq!(featured::order(2, count), [1, 2, 0]);
}
#[test]
fn leap_day_has_valid_profile_edit_bounds() {
    let date = DayDate::new(2024, 2, 29).unwrap();
    assert_eq!(
        profile::year_from(date, -1),
        DayDate::new(2023, 2, 28).unwrap()
    );
    assert_eq!(
        profile::year_from(date, 1),
        DayDate::new(2025, 2, 28).unwrap()
    );
}
#[test]
fn graph_uses_all_samples_and_a_visible_minimum() {
    use activity::{Metric, ranges};
    let series = [Metric::Elevation, Metric::Heart, Metric::Pace].map(ranges);
    for bars in &series {
        assert_eq!(bars.len(), hike().observations.len());
        assert!(!bars.is_empty());
        assert!(
            bars.iter()
                .all(|(base, height)| (0.0..=1.0).contains(base) && (0.15..=1.0).contains(height))
        );
    }
    assert_ne!(series[0], series[1]);
    assert_ne!(series[1], series[2]);
}
