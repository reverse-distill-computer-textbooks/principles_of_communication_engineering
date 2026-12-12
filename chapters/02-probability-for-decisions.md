# 2. Probability for uncertain observations

Probability separates an experiment, the events one can discuss, and the numerical quantities computed from the experiment. Communication design uses all three: the experiment describes the link, events define errors, and numerical observations become inputs to a receiver.

## 2.1 Observed randomness and repeatable trials

A random experiment needs enough procedural detail that repeating it has a clear meaning. The resulting relative frequency is an estimate, not a definition of the true probability for every context. Consecutive observations may share the same environment and thus carry less independent evidence than their count suggests.

**Why and when.** Use repeated trials to assess whether a probability model describes operating conditions. Use trials across relevant conditions when the receiver will face them in service.

**Worked example.** Two sets of 100 checks each produce 10 errors. In one set errors are dispersed, and in the other they occur in one run of ten. Both have empirical error frequency 0.10, but a packet containing ten neighboring samples is much more exposed to a burst in the second set. Keep acquisition order when it might matter.

## 2.2 Building a mathematical probability model

A sample space lists outcomes, events are subsets on which probability is defined, and a probability measure gives the whole space mass 1 and is countably additive over disjoint events. A signal detector usually specifies a joint model by choosing message probabilities and an observation distribution for each message. Conditional probability divides a joint mass by the conditioning event's mass, when positive. Independence instead asserts that joint masses factor: events are not independent merely because they are physically distinct.

**Why and when.** Use total probability to aggregate hidden cases. Use Bayes' rule to invert the link from a known likelihood to the posterior required for a decision. Check independence before multiplying likelihoods from multiple samples.

**Worked example.** Choose one of two noise settings with equal probability, then generate two conditionally independent error flags. The flag probability is 0.1 in the first setting and 0.5 in the second. Each flag has marginal probability 0.3, but both occur with probability (0.01 + 0.25) ÷ 2 = 0.13, not 0.09. Conditional independence given the setting does not imply marginal independence.

## 2.3 Variables, distributions, and transformations

A random variable maps outcomes to numbers. Its CDF, F(x) = P(X ≤ x), works for discrete, continuous, and mixed distributions. A density is a local rate of probability per unit, not the probability of a single point. For a vector, the joint law is not determined by the marginals; a joint density integrates over a region, and marginalization integrates over coordinates that are not observed. For continuous variables, a conditional density can be obtained by dividing the joint density by the marginal density where positive. Equal laws do not imply equality on the same trial: a fair sign X and −X have identical distributions but always disagree.

**Why and when.** Use a CDF for threshold events, joint densities to keep dependence through transformations, and a hybrid law when a continuous measurement hits a discrete saturation point. Never integrate away a point mass.

**Worked example.** Let X be uniform on [−2, 2] and set Y = max(0, X). The mass at zero is 1/2, and on (0, 2] the density is 1/4. Therefore P(Y ≤ 1) = 3/4. Another transformation, Z = X², folds both halves onto the same range: for 0 ≤ z ≤ 4, P(Z ≤ z) = P(−√z ≤ X ≤ √z) = √z/2. An inverse formula that retains only one branch gets half the mass.

## 2.4 Expectations and moments

Expectation averages a numerical score over the distribution. To compute E[g(X)], average g(x) against the original law of X; finding the law of g(X) first is optional. Variance is E[X²] − E[X]² when finite. For a vector, its covariance matrix collects second moments about the mean. Linearity of expectation does not require independence; the simplification Var(X + Y) = Var(X) + Var(Y) requires zero covariance and finite variances.

**Why and when.** Use expected loss to evaluate a decision rule, variance to budget fluctuating energy, and covariance to detect opportunities to average away noise or cancel shared disturbance. A mean alone is not a tail guarantee.

**Worked example.** Two unbiased voltage measurements each have variance 4 and covariance 3. Their average has variance (4 + 4 + 2×3)/4 = 3.5, not 2. Their difference has variance 4 + 4 − 2×3 = 2; shared noise tends to cancel when subtracting.

## 2.5 Concentration and the central limit approximation

The weak law says a sample mean of IID variables with finite variance approaches its mean in probability; Chebyshev's inequality already gives a bound proportional to 1/n. A Chernoff bound uses P(S ≥ a) ≤ exp(−ta) E[exp(tS)] for t > 0 and optimizes t where the moment-generating function exists. The central limit theorem instead describes the typical scaled fluctuations: for IID finite-variance variables with positive variance, (S − nμ)/(σ√n) converges in law to a standard normal.

**Why and when.** Use the weak law to reason about stability of averages, Chernoff for a conservative analytic tail certificate, and the CLT for approximate quantiles near the center of a suitable sum. A good CLT approximation in the middle need not justify a one-in-a-billion tail estimate.

**Worked example.** For 100 independent fair bits, the probability of at least 70 ones is bounded by exp(−100D(0.7 ∥ 0.5)), where D(p ∥ q) = p ln(p/q) + (1−p) ln((1−p)/(1−q)). The bound is about 0.000267. The exact answer is a binomial tail sum; the exponential bound is a certificate without evaluating that sum. For correlated bits, the step that factors the moment-generating function must be reconsidered.

## Appendix 2A. Invertible coordinate changes

For a differentiable one-to-one transformation y = g(x), the transformed density is f_X(g⁻¹(y)) × |det Dg⁻¹(y)| on the transformed support. The determinant compensates for how volumes change. If U = X + Y and V = X − Y, then x = (u+v)/2 and y = (u−v)/2. The inverse Jacobian has determinant −1/2. A unit density on a unit square becomes density 1/2 over the image of that square, not over an axis-aligned bounding box.

## Review: tell conditioning from independence

**Q.** Why doesn't E[X²] equal E[X]² for a fair random sign?

**A.** The signs cancel in the mean, but both squares equal 1. Its variance is 1.

**Q.** Can a variable with a continuous input and deterministic transformation have an atom?

**A.** Yes. A saturator or rectifier can collapse an entire input region to one output. The probability of that region becomes mass at the corresponding output value.
