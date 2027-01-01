// Vector-based algorithms
// All 7 algorithms from the Python original

pub mod chebyshev;
pub mod correlation;
pub mod euclidean;
pub mod kulsinski;
pub mod mahalanobis;
pub mod manhattan;
pub mod minkowski;

#[cfg(test)]
mod normalization_tests {
    use super::{
        chebyshev::Chebyshev, correlation::Correlation, euclidean::Euclidean, kulsinski::Kulsinski,
        mahalanobis::Mahalanobis, manhattan::Manhattan, minkowski::Minkowski,
    };
    use crate::VectorDistance;

    fn assert_normalized(algorithm: &dyn VectorDistance, a: &[f64], b: &[f64]) {
        let distance = algorithm.vector_distance(a, b);
        let maximum = algorithm.vector_maximum(a, b);
        let normalized = algorithm.vector_normalized_distance(a, b);
        let similarity = algorithm.vector_normalized_similarity(a, b);

        assert!(distance.is_finite() && distance >= 0.0);
        assert!(maximum.is_finite() && maximum >= distance);
        assert!((0.0..=1.0).contains(&normalized));
        assert!((0.0..=1.0).contains(&similarity));
        assert!((normalized + similarity - 1.0).abs() < 1e-10);
        if distance > 0.0 {
            assert!(normalized > 0.0);
        }
    }

    #[test]
    fn signed_vector_normalization() {
        let algorithms: [(&str, &dyn VectorDistance); 11] = [
            ("Chebyshev", &Chebyshev),
            ("Correlation", &Correlation),
            ("Euclidean", &Euclidean::new()),
            ("Squared Euclidean", &Euclidean::squared()),
            ("Kulsinski", &Kulsinski),
            ("Mahalanobis", &Mahalanobis::new()),
            ("Manhattan", &Manhattan),
            ("Minkowski p=1", &Minkowski::new(1.0, 1.0)),
            ("Minkowski p=2", &Minkowski::default()),
            ("Minkowski zero weight", &Minkowski::new(2.0, 0.0)),
            ("Minkowski p=3", &Minkowski::new(3.0, 2.5)),
        ];
        let cases: &[(&[f64], &[f64])] = &[
            (&[10.0], &[-10.0]),
            (&[-1.0], &[-5.0]),
            (&[-1.0, -2.0, -3.0], &[-5.0, -1.0, -4.0]),
            (&[-3.0, 2.0, 4.0], &[3.0, -2.0, -4.0]),
            (&[-2.0, 0.0, 8.0], &[1.0, -4.0, 0.0]),
            (&[-1.0, 2.0], &[-1.0, 2.0]),
            (&[0.0, 0.0], &[0.0, 0.0]),
            (&[], &[]),
        ];

        for (name, algorithm) in algorithms {
            for &(a, b) in cases {
                assert!(
                    algorithm.vector_maximum(a, b) >= algorithm.vector_distance(a, b),
                    "{name}: maximum must bound distance for {a:?}, {b:?}"
                );
                assert_normalized(algorithm, a, b);
                assert_normalized(algorithm, b, a);
            }
        }
    }

    #[test]
    fn manhattan_signed_regressions() {
        assert_eq!(Manhattan.vector_maximum(&[10.0], &[-10.0]), 20.0);
        assert_eq!(Manhattan.vector_normalized_distance(&[10.0], &[-10.0]), 1.0);
        assert_eq!(Manhattan.vector_maximum(&[-1.0], &[-5.0]), 6.0);
        let normalized = Manhattan.vector_normalized_distance(&[-1.0], &[-5.0]);
        assert!((normalized - 2.0 / 3.0).abs() < 1e-10);
    }

    #[test]
    fn mahalanobis_signed_covariance_normalization() {
        // A positive definite inverse covariance with negative off-diagonals.
        // The covariance-weighted distance can exceed the Euclidean bound.
        let inverse_covariance = vec![vec![4.0, -2.0], vec![-2.0, 5.0]];
        let algorithm = Mahalanobis::with_inverse_covariance(inverse_covariance);
        for (a, b) in [
            ([-3.0, 2.0], [3.0, -2.0]),
            ([-1.0, -3.0], [-4.0, -2.0]),
            ([0.0, 0.0], [0.0, 0.0]),
        ] {
            assert_normalized(&algorithm, &a, &b);
            assert_normalized(&algorithm, &b, &a);
        }
    }
}
