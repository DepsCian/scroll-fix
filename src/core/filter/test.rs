use std::time::Duration;
use super::Filt;

#[test]
fn same_direction_passes() {
    let mut f = Filt::new(Duration::from_millis(60));
    assert!(f.check(1));
    assert!(f.check(1));
    assert!(f.check(3));
    std::thread::sleep(Duration::from_millis(70));
    assert!(f.check(-1));
}

#[test]
fn inversion_within_threshold_dropped() {
    let mut f = Filt::new(Duration::from_millis(60));
    assert!(f.check(1));
    assert!(!f.check(-1));
}

#[test]
fn inversion_after_threshold_passes() {
    let mut f = Filt::new(Duration::from_millis(60));
    assert!(f.check(1));
    std::thread::sleep(Duration::from_millis(70));
    assert!(f.check(-1));
}

#[test]
fn zero_value_passes() {
    let mut f = Filt::new(Duration::from_millis(60));
    assert!(f.check(0));
    assert!(f.check(1));
    assert!(f.check(0));
}

#[test]
fn hi_res_accumulator_pattern() {
    let mut f = Filt::new(Duration::from_millis(60));
    assert!(f.check(120));
    assert!(f.check(120));
    assert!(!f.check(-120));
    assert!(f.check(120));
}

#[test]
fn bounce_sequence() {
    let mut f = Filt::new(Duration::from_millis(60));
    assert!(f.check(1));
    assert!(!f.check(-1));
    assert!(f.check(1));
    assert!(!f.check(-1));
    std::thread::sleep(Duration::from_millis(70));
    assert!(f.check(-1));
}

#[test]
fn direction_reversal_twice() {
    let mut f = Filt::new(Duration::from_millis(60));
    assert!(f.check(1));
    assert!(!f.check(-1));
    std::thread::sleep(Duration::from_millis(70));
    assert!(f.check(-1));
    assert!(!f.check(1));
    std::thread::sleep(Duration::from_millis(70));
    assert!(f.check(1));
}
