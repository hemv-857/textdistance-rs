//! Cross-algorithm contracts for the string Distance/Similarity traits.
//! VectorDistance has a separate normalization contract (issue #21).

use super::edit::{
    damerau_levenshtein::DamerauLevenshtein, gotoh::Gotoh, hamming::Hamming, jaro::Jaro,
    jaro_winkler::JaroWinkler, levenshtein::Levenshtein, mlipns::MLIPNS,
    needleman_wunsch::NeedlemanWunsch, smith_waterman::SmithWaterman, strcmp95::StrCmp95,
};
use crate::{Distance, Similarity};
use proptest::prelude::*;
use proptest::test_runner::TestCaseResult;

// Small, repetitive alphabet plus multibyte characters makes both matching
// and mismatching Unicode sequences common. Independently varying lengths
// exercise unequal sequences; explicit empty cases below cover all directions.
fn sequence() -> impl Strategy<Value = Vec<char>> {
    proptest::collection::vec(
        prop_oneof![Just('a'), Just('b'), Just('c'), Just('é'), Just('🦀')],
        0..=12,
    )
}

fn check_values(
    name: &str,
    maximum: f64,
    distance: f64,
    normalized_distance: f64,
    normalized_similarity: f64,
) -> TestCaseResult {
    prop_assert!(
        maximum.is_finite() && maximum >= 0.0,
        "{}: invalid maximum {}",
        name,
        maximum
    );
    prop_assert!(
        distance.is_finite() && distance >= 0.0,
        "{}: invalid distance {}",
        name,
        distance
    );
    // Small tolerance allows rounding in floating-point alignment scores.
    let tolerance = 1e-12 * maximum.max(1.0);
    prop_assert!(
        distance <= maximum + tolerance,
        "{}: distance {} exceeds maximum {}",
        name,
        distance,
        maximum
    );
    prop_assert!(
        normalized_distance.is_finite() && normalized_distance >= 0.0,
        "{}: invalid normalized distance {}",
        name,
        normalized_distance
    );
    prop_assert!(
        normalized_distance <= 1.0 + 1e-12,
        "{}: normalized distance exceeds one: {}",
        name,
        normalized_distance
    );
    prop_assert!(
        normalized_similarity.is_finite(),
        "{}: invalid normalized similarity {}",
        name,
        normalized_similarity
    );
    prop_assert!(
        (normalized_similarity - (1.0 - normalized_distance)).abs() <= 1e-12,
        "{}: normalized similarity {} is not the complement of {}",
        name,
        normalized_similarity,
        normalized_distance
    );
    Ok(())
}

fn check_distance(name: &str, algorithm: &dyn Distance, a: &[char], b: &[char]) -> TestCaseResult {
    check_values(
        name,
        algorithm.maximum(a, b),
        algorithm.distance(a, b),
        algorithm.normalized_distance(a, b),
        algorithm.normalized_similarity(a, b),
    )
}

fn check_similarity(
    name: &str,
    algorithm: &dyn Similarity,
    a: &[char],
    b: &[char],
) -> TestCaseResult {
    check_values(
        name,
        algorithm.maximum(a, b),
        algorithm.distance(a, b),
        algorithm.normalized_distance(a, b),
        algorithm.normalized_similarity(a, b),
    )
}

fn check_algorithms(a: &[char], b: &[char]) -> TestCaseResult {
    let distances: &[(&str, &dyn Distance)] = &[
        ("Hamming", &Hamming),
        ("Levenshtein", &Levenshtein),
        (
            "DamerauLevenshtein (restricted)",
            &DamerauLevenshtein::new(),
        ),
        (
            "DamerauLevenshtein (unrestricted)",
            &DamerauLevenshtein::unrestricted(),
        ),
    ];
    let similarities: &[(&str, &dyn Similarity)] = &[
        ("Jaro", &Jaro::jaro()),
        ("JaroWinkler", &JaroWinkler::new()),
        (
            "JaroWinkler (long tolerance)",
            &JaroWinkler::long_tolerance(),
        ),
        ("StrCmp95", &StrCmp95::new()),
        ("StrCmp95 (long strings)", &StrCmp95 { long_strings: true }),
        ("MLIPNS", &MLIPNS::new()),
        ("NeedlemanWunsch", &NeedlemanWunsch::new()),
        (
            "NeedlemanWunsch (fractional penalty)",
            &NeedlemanWunsch::with_gap_cost(0.5),
        ),
        ("SmithWaterman", &SmithWaterman::new()),
        (
            "SmithWaterman (fractional penalty)",
            &SmithWaterman::with_gap_cost(0.5),
        ),
        ("Gotoh", &Gotoh::new()),
        ("Gotoh (custom penalties)", &Gotoh::with_costs(2.0, 0.5)),
    ];
    for (name, algorithm) in distances {
        check_distance(name, *algorithm, a, b)?;
    }
    for (name, algorithm) in similarities {
        check_similarity(name, *algorithm, a, b)?;
    }
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    #[test]
    fn normalization_invariants(a in sequence(), b in sequence()) {
        check_algorithms(&a, &b)?;
        check_algorithms(&b, &a)?;
        check_algorithms(&a, &a)?;
        check_algorithms(&a, &[])?;
        check_algorithms(&[], &b)?;
    }
}

#[test]
fn empty_and_disjoint_sequences() {
    for (a, b) in [
        ("", ""),
        ("", "abc"),
        ("🦀é", ""),
        ("aaa", "bbb"),
        ("a", "bbb"),
    ] {
        let a: Vec<char> = a.chars().collect();
        let b: Vec<char> = b.chars().collect();
        check_algorithms(&a, &b).unwrap_or_else(|error| panic!("{a:?}, {b:?}: {error}"));
    }
}

// Verify that a bad maximum triggers the shared bound assertion, even when
// the normalized complement is still mathematically correct.
#[test]
fn invariant_rejects_broken_maximum_override() {
    struct BrokenMaximum;
    impl Distance for BrokenMaximum {
        fn distance(&self, a: &[char], b: &[char]) -> f64 {
            Hamming.distance(a, b)
        }

        fn maximum(&self, _a: &[char], _b: &[char]) -> f64 {
            1.0
        }
    }

    let error = check_distance("BrokenMaximum", &BrokenMaximum, &['a', 'a'], &['b', 'b'])
        .expect_err("a maximum below the distance must fail");
    assert!(error.to_string().contains("distance 2 exceeds maximum 1"));
}

#[test]
fn signed_alignment_scores_keep_raw_values_and_have_bounded_normalization() {
    let a = ['a', 'b', 'c'];
    let empty = [];

    let nw = NeedlemanWunsch::new();
    assert_eq!(nw.similarity(&a, &empty), -3.0);
    assert_eq!(nw.distance(&a, &empty), 6.0);
    assert_eq!(nw.maximum(&a, &empty), 6.0);
    assert_eq!(nw.normalized_distance(&a, &empty), 1.0);

    let gotoh = Gotoh::with_costs(2.0, 0.5);
    assert_eq!(gotoh.similarity(&a, &empty), -3.0);
    assert_eq!(gotoh.distance(&a, &empty), 3.0);
    assert_eq!(gotoh.maximum(&a, &empty), 3.0);
    assert_eq!(gotoh.normalized_distance(&a, &empty), 1.0);
}
