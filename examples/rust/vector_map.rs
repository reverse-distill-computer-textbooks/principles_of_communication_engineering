//! Offline real-vector MAP with shared two-dimensional Gaussian covariance.
fn detect(
    y: [f64; 2],
    means: &[[f64; 2]],
    priors: &[f64],
    [a, b, d]: [f64; 3],
) -> Result<(usize, Vec<f64>), &'static str> {
    if ![a, b, d, y[0], y[1]].iter().all(|x| x.is_finite()) || a <= 0.0 {
        return Err("finite input and positive covariance required");
    }
    let l11 = a.sqrt();
    let l21 = b / l11;
    let pivot = d - l21 * l21;
    if !pivot.is_finite() || pivot <= 0.0 {
        return Err("covariance must be positive definite");
    }
    if means.is_empty() || means.len() != priors.len() {
        return Err("one prior per class required");
    }
    if !priors.iter().all(|p| p.is_finite() && *p > 0.0)
        || (priors.iter().sum::<f64>() - 1.0).abs() > 1e-12
    {
        return Err("priors must be positive and sum to one");
    }
    let l22 = pivot.sqrt();
    let mut scores = Vec::with_capacity(means.len());
    let mut best = 0;
    for (i, (&[mx, my], &p)) in means.iter().zip(priors).enumerate() {
        if !mx.is_finite() || !my.is_finite() {
            return Err("finite means required");
        }
        let zx = (y[0] - mx) / l11;
        let zy = (y[1] - my - l21 * zx) / l22;
        let score = p.ln() - 0.5 * (zx * zx + zy * zy);
        if !score.is_finite() {
            return Err("score overflow");
        }
        if i == 0 || score > scores[best] {
            best = i;
        }
        scores.push(score);
    }
    Ok((best, scores))
}

fn main() {
    for (name, cov, priors) in [
        ("independent", [2.0, 0.0, 2.0], [0.5, 0.5]),
        ("correlated", [2.0, 1.6, 2.0], [0.5, 0.5]),
        ("correlated, unequal priors", [2.0, 1.6, 2.0], [0.1, 0.9]),
    ] {
        let (winner, scores) = detect([1.25, 0.75], &[[0.0, 0.0], [2.0, 0.0]], &priors, cov).unwrap();
        println!("{name}: class {winner}, log-odds {:+.6}", scores[1] - scores[0]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compare_with_explicit_inverse() {
        let means = [[-1.5, 1.0], [2.0, -2.0], [1.75, 0.25]];
        let mut count = 0;
        for a in [2.0, 4.0] {
            for b in [-1.0, 0.0, 1.0] {
                for d in [2.0, 3.0] {
                    for priors in [[0.25, 0.25, 0.5], [0.2, 0.6, 0.2]] {
                        for i in -5..=5 {
                            for j in -5..=5 {
                                let y = [i as f64 / 4.0, j as f64 / 4.0];
                                let (best, scores) = detect(y, &means, &priors, [a, b, d]).unwrap();
                                let mut oracle = [0.0; 3];
                                for (k, [mx, my]) in means.iter().copied().enumerate() {
                                    let (dx, dy) = (y[0] - mx, y[1] - my);
                                    oracle[k] = priors[k].ln()
                                        - (d * dx * dx - 2.0 * b * dx * dy + a * dy * dy)
                                            / (2.0 * (a * d - b * b));
                                    assert!((oracle[k] - scores[k]).abs() < 1e-12);
                                }
                                assert!(oracle.iter().all(|s| oracle[best] + 1e-12 >= *s));
                                count += 1;
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(count, 2_904);
    }

    #[test]
    fn tie_and_bad_inputs() {
        let means = [[-1.0, 0.0], [1.0, 0.0]];
        let y = [0.0, 0.0];
        assert_eq!(detect(y, &means, &[0.5, 0.5], [1.0, 0.0, 1.0]).unwrap().0, 0);
        for cov in [[1.0, 1.0, 1.0], [-1.0, 0.0, 1.0], [1.0, f64::NAN, 1.0]] {
            assert!(detect(y, &means, &[0.5, 0.5], cov).is_err());
        }
        for p in [[0.5, 0.4], [1.0, 0.0], [f64::NAN, 0.5]] {
            assert!(detect(y, &means, &p, [1.0, 0.0, 1.0]).is_err());
        }
        assert!(detect(y, &means, &[1.0], [1.0, 0.0, 1.0]).is_err());
        assert!(detect(y, &[[f64::MAX, 0.0]], &[1.0], [1.0, 0.0, 1.0]).is_err());
    }
}
