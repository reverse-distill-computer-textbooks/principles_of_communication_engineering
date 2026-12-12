"""Two-dimensional Gaussian MAP with a shared covariance.

This is an offline detector for real vectors, not a waveform receiver.
The covariance is specified as (variance_x, covariance_xy, variance_y).
"""
import math


def detect(y, means, priors, covariance):
    """Return the first MAP class on ties and its peers' log scores."""
    a, b, d = covariance
    if not all(map(math.isfinite, (a, b, d, *y))) or a <= 0:
        raise ValueError("finite input and positive covariance required")
    l11 = math.sqrt(a)
    l21 = b / l11
    pivot = d - l21 * l21
    if not math.isfinite(pivot) or pivot <= 0:
        raise ValueError("covariance must be positive definite")
    if len(means) != len(priors) or not means:
        raise ValueError("one prior per class required")
    if not all(math.isfinite(p) and p > 0 for p in priors) or not math.isclose(
        sum(priors), 1.0, rel_tol=0.0, abs_tol=1e-12
    ):
        raise ValueError("priors must be positive and sum to one")

    l22 = math.sqrt(pivot)
    scores = []
    for (mx, my), prior in zip(means, priors):
        if not all(map(math.isfinite, (mx, my))):
            raise ValueError("finite means required")
        zx = (y[0] - mx) / l11
        zy = (y[1] - my - l21 * zx) / l22
        score = math.log(prior) - 0.5 * (zx * zx + zy * zy)
        if not math.isfinite(score):
            raise ValueError("score overflow")
        scores.append(score)
    return max(range(len(scores)), key=scores.__getitem__), scores


if __name__ == "__main__":
    for name, cov, priors in [
        ("independent", (2, 0, 2), (0.5, 0.5)),
        ("correlated", (2, 1.6, 2), (0.5, 0.5)),
        ("correlated, unequal priors", (2, 1.6, 2), (0.1, 0.9)),
    ]:
        winner, scores = detect((1.25, 0.75), [(0, 0), (2, 0)], priors, cov)
        print(f"{name}: class {winner}, log-odds {scores[1]-scores[0]:+.6f}")
