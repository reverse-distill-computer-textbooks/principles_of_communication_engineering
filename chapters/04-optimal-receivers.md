# 4. Designing an optimal receiver

The waveform measured at the receiver is not the message. The receiver must pick a hypothesis about the message from noise-corrupted evidence. There are three separate questions: which mistakes matter, which features of the waveform retain the evidence, and what error remains when the best rule uses those features?

## 4.1 Choose a decision rule from a loss model

A receiver assigns every observation y to a decision region. To minimize mean loss, choose the action a that minimizes Σᵢ L(a,i) P(i | y), where L(a,i) is the cost of choosing a when i was sent. For 0–1 loss (all mistakes cost the same), this is maximum a posteriori (MAP) detection. You can compare πᵢ p(y | i) without computing the common denominator p(y). Maximum likelihood (ML) instead compares p(y | i) alone, and coincides with MAP when the prior probabilities are equal. For a binary decision with zero correct-decision costs, choose hypothesis 1 if p(y|1)/p(y|0) > L(1,0) π₀ / [L(0,1) π₁]. Specify a tie rule when equal scores can occur with positive probability.

**Why and when.** Pick the criterion before designing the filter. Use MAP for symbol-error rate when source weights are known; use a loss-weighted rule if some errors are more expensive. A separate constraint on false alarms calls for a likelihood-ratio threshold chosen to meet that constraint, not necessarily the MAP threshold.

**Worked check.** Let means be −1 and +1, with independent additive normal noise of variance 1. Then log[p(y|1)/p(y|0)] = 2y. With π₀=0.8 and π₁=0.2, the MAP boundary is y=(ln 4)/2≈0.693, not zero. At y=0.5, ML picks +1 but MAP picks −1. Multiplying the false-negative cost by four relative to a false positive moves this particular MAP boundary back to zero.

## 4.2 Translate noise into a distance between vectors

Write y=sᵢ+n for a vector signal sᵢ. For mean-zero Gaussian n with a common positive-definite covariance K, MAP minimizes (y−sᵢ)ᵀ K⁻¹ (y−sᵢ) − 2 ln πᵢ. If K=σ²I and priors are equal, these are Euclidean nearest-neighbor regions whose boundaries are perpendicular bisectors. With colored noise, a Cholesky factor K=LLᵀ allows you to solve Lz=y−sᵢ so the squared metric is zᵀz. Directions with high noise variance count less. Several observations can be concatenated into one vector; likelihoods factor across components only when they are conditionally independent. For independent Gaussian observations, the log likelihoods add. With covariance depending on the sent signal, the log determinant term also matters, and boundaries need not be planes.

**Why and when.** This turns a continuous inference problem into comparisons against a finite set of templates. Use it when a vector is measured directly or when the waveform can be replaced by sufficient projections. Do not apply an equal-energy correlator blindly: expanding the metric leaves a template-energy term as well as a correlation term.

**Worked check.** The candidates are (0,0) and (2,2), y=(1.6,0.8), with equal priors. Euclidean squared distances are 3.20 and 1.60, so unweighted detection picks the second candidate. With K=diag(16,1), the distances become 0.80 and 1.45. In the quieter second coordinate, 0.8 points more strongly toward the first candidate.

[Try correlated-noise detection in Python and Rust](../start.md#correlated-noise-lab).

## 4.3 Keep the informative coordinates of a waveform

Take a finite set of real signals over a fixed observation window and let {φₖ} be an orthonormal basis for their span, with inner product ⟨u,v⟩=∫u(t)v(t) dt. Write each candidate as sᵢ(t)=Σₖ sᵢₖφₖ(t), and obtain yₖ=⟨r,φₖ⟩ from the received waveform. White Gaussian noise with two-sided spectral density N₀/2 gives independent normal noise coordinates of variance N₀/2. The components orthogonal to every candidate contain only independent noise, so they cancel from likelihood ratios. The same argument applies to the span of the differences between candidates after removal of any common deterministic component. Rotation to another orthonormal basis changes the coordinates, not signal distances or the decision. With colored Gaussian noise, projected noise outside the signal span may be correlated with noise inside it; first apply the appropriate whitening transformation, or model the full covariance.

**Why and when.** Use this reduction to prove which frontend measurements matter, not just to save data. It distinguishes a sufficient set of projections from samples that look reasonable but miss part of a pulse.

**Worked check.** Two unit-energy orthogonal pulses u and v give candidate coordinates (1,1) and (1,−1). The first score component is common to both, so with equal priors and white Gaussian noise the sign of ⟨r,v⟩ decides. A large ⟨r,u⟩ is not additional evidence for either message.

## 4.4 Implement the projections with correlators or matched filters

A correlator multiplies r by a template and integrates over the observation window. A matched filter for a real template s supported on [0,T] has impulse response h(t)=s(T−t) on that interval; evaluate its convolution output at T to get the same inner product. For complex signals, conjugate the reversed template. A bank of filters matched to a basis can replace a bank matched to every candidate when many templates share a low-dimensional span. For arbitrary real white-noise priors and energies, MAP compares ⟨r,sᵢ⟩ − ‖sᵢ‖²/2 + (N₀/2) ln πᵢ. A matched filter maximizes the sampled output SNR for a known pulse in white noise among linear filters; that result does not justify discarding timing, priors, or an energy term.

**Why and when.** Use a correlator to prototype a known aligned waveform detector. Matched filtering is convenient when looking for the same pulse at many sample times. With timing slips or imperfect coefficients, verify the effective cross-correlations; neither implementation automatically preserves the ideal decision.

**Worked check.** For real discrete samples r=[1,0,2] and template s=[1,−1,1], the dot product is 3. Convolution of r with the reversed template also gives 3 at index 2. A one-sample shift to index 1 yields −1; a filter with ideal coefficients can still fail with the wrong sampling instant.

## 4.5 Estimate errors from distances and overlap

For two equally likely signals in additive white Gaussian noise, with squared Euclidean distance d², the error probability is Q(d/(2σ)), σ²=N₀/2, where Q(t)=P(Z>t) for Z standard normal. This follows by projecting noise onto the line joining the signals: crossing the midpoint requires a displacement of at least d/2. Under equal-prior ML, crossing the plane against one competitor has probability Q(dᵢⱼ/(2σ)). Summing over competitors gives a union bound on conditional symbol error; events overlap, so the sum is not generally exact. Cap it at one. With unequal priors, recompute boundary displacements before using a pairwise bound.

Equivalent constellations have identical performance after a common translation or orthogonal transform under white noise, but a translation may change total transmit energy. Rectangular constellations with separable decision coordinates can have an exact success probability as the product of their coordinate success probabilities. Orthogonal signals of energy E have distance √(2E); zero-centroid simplex signals with M equal energies and mutual inner product −E/(M−1) have distance √(2EM/(M−1)). Symmetry can make conditional errors equal when priors and geometry share it; equal energies alone are insufficient.

**Why and when.** Use exact binary or separable formulas when available. Use pairwise bounds for a quick design comparison at low error rates, but include the count of close competitors; two constellations with the same nearest distance need not have the same error probability.

**Worked check.** With σ=1 and the four equiprobable corner signals (±1,±1), coordinates are decoded by signs; exact symbol error is 1−[1−Q(1)]²≈0.292. The union bound for one corner is 2Q(1)+Q(√2)≈0.396. The diagonal competitor contributes to the bound even though its crossing is not a disjoint additional failure.

## Appendix 4A. Use orthonormal expansions without changing the problem

Normalize a nonzero template v₁ to get φ₁. For v₂, subtract ⟨v₂,φ₁⟩φ₁ and normalize the residual if it is nonzero; repeat with every existing basis vector for later templates. For real sampled signals and spacing Δt, the inner product approximating the continuous one is Δt times the sample dot product. Include that factor consistently. In exact arithmetic, squared energy equals the sum of squared coordinates for vectors in the span. In floating-point work, check orthogonality and drop only components below a justified threshold; QR is preferable for ill-conditioned template sets.

**Worked check.** With the usual sample dot product, v₁=(1,1) and v₂=(1,0) yield φ₁=(1,1)/√2 and φ₂=(1,−1)/√2. v₂ has two coordinates 1/√2 whose squares sum to 1, conserving its energy.

## Review questions and answers

**Does correlated noise always imply that there are more signal coordinates?** No. The signal space still has the same dimension after an invertible whitening transform, but the useful linear measurements change.

**If two templates are equally correlated with the observation, is the decision necessarily a tie?** No. The smaller-energy template has a better white-noise ML score; different priors can shift a MAP score further.

**Does minimizing symbol error also minimize bit error for arbitrary labels?** Not in general. Symbol MAP uses whole-symbol 0–1 loss. Minimizing expected Hamming loss instead uses posterior bit marginals if any bit vector is allowed as a decision.
