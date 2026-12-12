# 3. Working with random waveforms

A noise trace captured by an instrument is one realization. A random process is a model for all traces the setup could have produced. It links uncertainty at one sample to the uncertainty elsewhere in the trace.

## 3.1 Describing a process through its sample vectors

Write X(t) for the random variable at time t and x(t) for one realized trace. For each finite selection t₁, …, tₖ, the law of (X(t₁), …, X(tₖ)) describes what a multichannel sample recorder could observe. A full specification needs these laws to agree upon dropping sample coordinates. Strict stationarity means those joint laws are unchanged by a common time shift. Wide-sense stationarity instead requires finite second moments, constant mean, and covariance depending only on lag. Stationarity alone does not justify estimating an ensemble property from one arbitrarily long trace.

**Why and when.** Use finite sample vectors for sampled-receiver calculations. Use a stationary window only when the environment looks comparable throughout it; acquisition warm-up or changing link gain may require separate windows.

**Worked example.** Take one fair sign A for a device and set X[n] = A forever. The process is stationary, because shifting any existing trace changes nothing. Its ensemble mean is zero; the time average of a single device is +1 or −1 indefinitely. Stationarity is not ergodicity.

## 3.2 How impulse noise acquires memory

Signals arriving at different times can overlap after a filter. In discrete time, model arrivals by IID centered impulses Z[n] with variance σ², and write X[n] = Σₖ h[k]Z[n−k] for a finite impulse response. Mean and covariance follow from linearity and the vanishing cross terms for independent, zero-mean inputs. Two outputs can share an input even if the inputs are independent.

**Why and when.** Use an impulse-train model when short disturbances spread out through known analog or digital filtering. Estimate dependence after the filter, not from the independence assumptions before it. Rare, large impulses can remain non-Gaussian even when ordinary fluctuations look normal.

**Worked example.** Set h[0]=1 and h[1]=1/2. Then Var(X[n]) = 1.25σ² and Cov(X[n], X[n−1]) = 0.5σ², since the two outputs share Z[n−1]. Covariance vanishes beyond one lag. The lag-one correlation coefficient is 0.4; multiplying consecutive likelihoods as if the samples were independent is unjustified.

## 3.3 Why noise can become jointly Gaussian

A joint characteristic function is φ_X(u) = E[exp(i uᵀX)] for a real random vector X. Independent vector sums multiply these functions, and φ_X(tu) is the characteristic function of the scalar projection uᵀX. In the IID multivariate CLT with finite covariance, the centered and scaled vector sum approaches a Gaussian with that covariance. The proof can apply the scalar CLT to each projection and use the fact that all projection laws together determine the vector law. A covariance matrix with rank below the ambient dimension puts a Gaussian on a lower-dimensional subspace; the ordinary inverse-and-determinant density requires full rank.

**Why and when.** Consider the approximation when many small, independent contributions combine and no single term dominates. Verify the joint behavior: normal-looking coordinate histograms are not a test of joint Gaussianity.

**Worked example.** Let X be standard normal and let independent S be a fair sign. Y = SX is also standard normal, and Cov(X,Y) = 0. Yet |Y|=|X| on every trial. If the pair were jointly Gaussian, the zero covariance would imply independence, contradicting the exact equality of magnitudes.

## 3.4 Gaussian processes through linear filters

A Gaussian process has a jointly Gaussian law for every finite sample vector. The mean function and covariance kernel specify those finite laws; the kernel must yield a positive semidefinite matrix for every finite selection of times. If a vector with mean m and covariance C is mapped by an affine transform y = Ax + b, its transformed parameters are Am + b and ACAᵀ, and Gaussianity is preserved. In particular a stationary Gaussian process with constant mean and lag-only covariance is strictly stationary.

**Why and when.** Use the Gaussian model for noise or disturbances whose joint behavior supports it. Then uncorrelated Gaussian coordinates are independent, making whitening a computational tool as well as a change of units. Whitening alone need not make non-Gaussian inputs independent.

**Worked example.** Let independent U and V have standard normal distributions. Take X₁=U and X₂=U+V. Their covariance matrix has rows (1,1) and (1,2). The transformed coordinates (X₁, X₂−X₁) are independent standard normals. The second transformation removes shared noise, whereas simply dividing X₂ by √2 would normalize its variance without removing correlation.

## 3.5 Correlation and power in frequency

For a real, zero-mean wide-sense stationary discrete-time process, R[k] = E[X[n+k]X[n]], and the power spectral density is the Fourier transform of R (as a spectral measure if lines are present). Mean-square power is R[0]; for an ordinary density S(ω) that equals (1/2π)∫₋π^π S(ω)dω. A stable LTI filter shapes the input spectrum by |H(ω)|². For nonzero means, decide whether the reported density describes the full autocorrelation (with a possible DC line) or centered covariance. Moving E inside an integral needs conditions, for example finite absolute expected integrated magnitude. Ideal continuous-time white noise has infinite integrated spectral density, so model measurements through finite-bandwidth filters rather than as point samples of a finite-variance waveform.

**Why and when.** Use correlations when you need dependence across time, and spectra when you need to estimate how noise varies across subbands. For jointly Gaussian processes, zero cross-covariance at all pairs of times implies independence of the processes; for other processes this implication need not hold.

**Worked example.** For the impulse model in §3.2, S(ω) = σ²(1.25 + cos ω): the spectrum at DC is nine times the spectrum at Nyquist. Its average over one frequency period is 1.25σ², matching the time-domain variance. A mismatch often means that a normalizing factor or two-sided convention was lost.

## Appendix 3A. Matrix notation for receiver calculations

A matrix can represent a projection, channel response, or coordinate change. Order matters: AB applies B before A. Solve linear systems rather than explicitly forming an inverse when computing numerical likelihoods. For Gaussian noise with positive-definite covariance C = LLᵀ, solve Lz = r for residual r; then zᵀz is the squared noise-normalized distance. Singular covariance requires a model on the supported subspace or justified regularization, not division by a zero pivot.

## Review: identify which claims survive filtering

**Q.** Is a sequence of white Gaussian samples still white after a moving-average filter?

**A.** It remains Gaussian, but it is generally colored. Shared input samples create nonzero correlations; the spectrum is shaped by the filter's squared gain.

**Q.** If two processes have the same spectrum, must every receiver give them the same error probability?

**A.** No. With matched means, the spectrum fixes second-order statistics, not general tail probabilities or joint laws. That stronger conclusion applies within a jointly Gaussian model.
