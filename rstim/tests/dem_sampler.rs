use rand::SeedableRng;
use rand::rngs::StdRng;
use rstim::dem::{DemTarget, DetectorErrorModel};

#[test]
fn dem_sample_deterministic_error() {
    let mut dem = DetectorErrorModel::new();
    dem.add_error(1.0, vec![DemTarget::Detector(0), DemTarget::Observable(0)]);
    let mut rng = StdRng::seed_from_u64(42);
    let (dets, obs) = dem.sample(&mut rng);
    assert_eq!(dets, vec![true]);
    assert_eq!(obs, vec![true]);
}

#[test]
fn dem_sample_no_error() {
    let mut dem = DetectorErrorModel::new();
    dem.add_error(0.0, vec![DemTarget::Detector(0)]);
    dem.add_detector(0, vec![]);
    let mut rng = StdRng::seed_from_u64(42);
    let (dets, obs) = dem.sample(&mut rng);
    assert_eq!(dets, vec![false]);
    assert!(obs.is_empty());
}

#[test]
fn dem_sample_statistical() {
    let mut dem = DetectorErrorModel::new();
    dem.add_error(0.5, vec![DemTarget::Detector(0)]);
    let mut rng = StdRng::seed_from_u64(42);
    let mut count = 0;
    for _ in 0..10000 {
        let (dets, _) = dem.sample(&mut rng);
        if dets[0] {
            count += 1;
        }
    }
    assert!((count as f64 / 10000.0 - 0.5).abs() < 0.05);
}

#[test]
fn dem_sample_two_errors_xor() {
    let mut dem = DetectorErrorModel::new();
    dem.add_error(1.0, vec![DemTarget::Detector(0)]);
    dem.add_error(1.0, vec![DemTarget::Detector(0)]);
    let mut rng = StdRng::seed_from_u64(42);
    let (dets, _) = dem.sample(&mut rng);
    assert_eq!(dets, vec![false]);
}

#[test]
fn dem_sample_with_repeat() {
    let mut body = DetectorErrorModel::new();
    body.add_error(1.0, vec![DemTarget::Detector(0)]);
    body.add_shift_detectors(1, vec![]);
    let mut dem = DetectorErrorModel::new();
    dem.add_repeat(3, body);
    let mut rng = StdRng::seed_from_u64(42);
    let (dets, _) = dem.sample(&mut rng);
    assert_eq!(dets, vec![true, true, true]);
}

#[test]
fn dem_sample_batch() {
    let mut dem = DetectorErrorModel::new();
    dem.add_error(0.5, vec![DemTarget::Detector(0)]);
    let mut rng = StdRng::seed_from_u64(42);
    let results = dem.sample_batch(1000, &mut rng);
    assert_eq!(results.detections.num_major(), 1);
    assert_eq!(results.detections.num_minor(), 1000);
    let count: usize = (0..1000).filter(|&s| results.detections.get(0, s)).count();
    assert!((count as f64 / 1000.0 - 0.5).abs() < 0.05);
}

#[test]
fn dem_sample_observable_only() {
    let mut dem = DetectorErrorModel::new();
    dem.add_error(1.0, vec![DemTarget::Observable(0)]);
    let mut rng = StdRng::seed_from_u64(42);
    let (dets, obs) = dem.sample(&mut rng);
    assert!(dets.is_empty());
    assert_eq!(obs, vec![true]);
}

#[test]
fn dem_sample_multiple_detectors() {
    let mut dem = DetectorErrorModel::new();
    dem.add_error(1.0, vec![DemTarget::Detector(0), DemTarget::Detector(2)]);
    dem.add_detector(1, vec![]);
    let mut rng = StdRng::seed_from_u64(42);
    let (dets, _) = dem.sample(&mut rng);
    assert_eq!(dets, vec![true, false, true]);
}

#[test]
fn dem_sample_batch_observable_flips() {
    let mut dem = DetectorErrorModel::new();
    dem.add_error(1.0, vec![DemTarget::Observable(0)]);
    let mut rng = StdRng::seed_from_u64(42);
    let results = dem.sample_batch(100, &mut rng);
    assert_eq!(results.observable_flips.num_major(), 1);
    let all_true = (0..100).all(|s| results.observable_flips.get(0, s));
    assert!(all_true);
}

#[test]
fn dem_sample_batch_with_repeat() {
    let mut body = DetectorErrorModel::new();
    body.add_error(1.0, vec![DemTarget::Detector(0)]);
    body.add_shift_detectors(1, vec![]);
    let mut dem = DetectorErrorModel::new();
    dem.add_repeat(3, body);
    let mut rng = StdRng::seed_from_u64(42);
    let results = dem.sample_batch(10, &mut rng);
    assert_eq!(results.detections.num_major(), 3);
    for det in 0..3 {
        for shot in 0..10 {
            assert!(results.detections.get(det, shot));
        }
    }
}

#[test]
fn dem_sample_separator_ignored() {
    let mut dem = DetectorErrorModel::new();
    dem.add_error(
        1.0,
        vec![
            DemTarget::Detector(0),
            DemTarget::Separator,
            DemTarget::Detector(1),
        ],
    );
    let mut rng = StdRng::seed_from_u64(42);
    let (dets, _) = dem.sample(&mut rng);
    assert_eq!(dets, vec![true, true]);
}

#[test]
fn dem_sample_batch_sparse_probability_matches_expected_rate() {
    let mut dem = DetectorErrorModel::new();
    let p = 0.005;
    dem.add_error(p, vec![DemTarget::Detector(0), DemTarget::Observable(0)]);
    let mut rng = StdRng::seed_from_u64(12345);
    let shots = 100_000;
    let results = dem.sample_batch(shots, &mut rng);
    let det_hits = (0..shots).filter(|&s| results.detections.get(0, s)).count();
    let obs_hits = (0..shots)
        .filter(|&s| results.observable_flips.get(0, s))
        .count();
    assert_eq!(det_hits, obs_hits);
    let empirical = det_hits as f64 / shots as f64;
    assert!(
        (empirical - p).abs() < 0.001,
        "expected rate near {p}, got {empirical}"
    );
}

#[test]
fn dem_sample_batch_handles_zero_and_non_word_multiple_shots() {
    let mut dem = DetectorErrorModel::new();
    dem.add_error(1.0, vec![DemTarget::Detector(0)]);
    dem.add_error(0.0, vec![DemTarget::Detector(1)]);
    dem.add_detector(1, vec![]);
    let mut rng = StdRng::seed_from_u64(7);

    let empty = dem.sample_batch(0, &mut rng);
    assert_eq!(empty.detections.num_major(), 2);
    assert_eq!(empty.detections.num_minor(), 0);

    let batch = dem.sample_batch(65, &mut rng);
    assert_eq!(batch.detections.num_minor(), 65);
    assert!((0..65).all(|s| batch.detections.get(0, s)));
    assert!((0..65).all(|s| !batch.detections.get(1, s)));
}
