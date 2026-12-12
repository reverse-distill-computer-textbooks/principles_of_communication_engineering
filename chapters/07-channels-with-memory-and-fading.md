# 7. Channels with filtering, phase uncertainty, and fading

The channel can modify the signal coordinates, correlate the noise, or change while a message is being sent. The first task is to state what is known at the receiver and what stays constant. A likelihood conditional on a measured gain, a likelihood integrating over an unknown gain, and a worst-case rule solve different problems.

## 7.1 Filtering as a change to signal and noise geometry

For a linear time-invariant channel with impulse response h, deterministic output is h * x. Sampled after pulse shaping, a useful equivalent model is y[k] = Σ_i g[i]a[k−i] + w[k], where g includes the transmit pulse, channel and receive filter. Nonzero off-center samples give intersymbol interference (ISI). If white discrete noise with variance σ² passes through a linear filter b, its output covariance at lag ℓ is σ² Σ_i b[i] b[i+ℓ] for real taps; it generally ceases to be white. An optimum Gaussian metric with common positive-definite covariance C uses (y−s)ᵀC⁻¹(y−s), equivalently Euclidean distance after whitening both y and each hypothesis.

**Why and when.** A detector matched to the input pulse can be mismatched to what the receiver sees. Estimate the effective channel and noise spectrum before equalizing; inverting very weak frequencies can amplify noise enormously.

**Worked example.** With g = (1, 1/2) and a[−1] = 0, symbols (1, −1, 1) give noiseless samples (1, −1/2, 1/2). The last sample would be +1 under an independent-symbol model. Filtering unit-variance white noise with b = (1, 1/2) gives variance 5/4 and adjacent covariance 1/2; the noise is neither unit-variance nor independent.

## 7.2 Modeling a bandpass waveform at baseband

Write a real narrowband waveform as x(t) = Re{u(t) exp(j2πf_c t)}. The complex envelope u = I + jQ stores two real coordinates. When the translated spectra do not overlap, an LTI passband channel can be represented by its response around +f_c as a complex baseband filter. Under the convention above the real-waveform energy is half the complex-envelope energy if the doubled-carrier cross term integrates to zero. An alternative √2 scaling removes that factor; choose one convention and use it consistently in comparisons.

**Why and when.** Complex baseband separates slowly changing modulation from rapid carrier oscillation, making offline analysis simpler. Do not assume the envelope gain is flat across a wide signal band or silently drop carrier-frequency offset.

**Worked example.** A constant +1 envelope emerges as j/2 when the effective gain is j/2: half amplitude, +π/2 phase. Magnitude alone hides rotation; a real-only detector sees zero even in the absence of noise.

## 7.3 Unknown amplitude and phase as nuisance parameters

For y = a s_m + w, known complex a leads to a coherent comparison of distances to a s_m. If a is unobserved with a stated prior, the Bayesian likelihood is the integral of p(y|m,a) against that prior. A different approach maximizes the likelihood over a for each candidate and is not generally equivalent. Uniform unknown phase can erase distinctions: if s₂ = −s₁ and phase is independent and uniformly distributed over a full circle for each observation, both hypotheses induce the same observation law.

**Why and when.** A carrier or channel estimate costs resources and may become stale, but ignoring the uncertainty can make an apparently strong signal unusable. Choose a rule consistent with the actual side information; noncoherent reception may rely instead on orthogonal observations, differential structure over a stable phase interval, or another distinguishable statistic.

**Worked example.** In the noiseless scalar model y = exp(jΘ)s, s ∈ {+1, −1}, Θ uniform: any observed angle is equally likely under either sign, so equal priors force 1/2 error. In a noiseless two-coordinate model transmitting either (1,0) or (0,1), the active coordinate identifies the message without revealing phase.

## 7.4 Fades on time and frequency scales

Fading describes variation in the effective channel gain, often because components of different phase add. When the signal bandwidth is small compared with the coherence bandwidth, a flat model y_k = a_k x_k + n_k can be useful; when gains differ across signal frequencies, use several taps or frequency subchannels. A channel can be approximately constant within a frame (block fading) yet vary widely across frames. Equal average received power does not imply equal outage or error probability. For ideal coherent Rayleigh flat fading at fixed transmit power, |a|² is exponential and instantaneous SNR γ is exponential with mean γ̄.

**Why and when.** Use an outage calculation when each frame sees one quasi-static gain and the link must meet a rate on that frame. Use average conditional error or an ergodic rate only when the scenario and coding span justify the averaging. State the linear-power units before using a formula.

**Worked example.** At an instantaneous threshold γ₀ = 2 and mean γ̄ = 10 (both linear), P(γ < γ₀) = 1 − exp(−0.2) ≈ 0.181. A nonfading constant-SNR link at 10 never falls below 2. Replacing the random gain by its average misses this distinction.

## 7.5 Coding to span multiple channel realizations

A code can spread information across independently faded observations in time, frequency, or other independent branches. An interleaver permutes coded symbols so nearby decoder positions are transmitted apart; invert the permutation before decoding. An interleaver adds no redundancy and does not create independent fades by itself. With known per-observation gain a_i and noise variance proportional to N_i, coherent soft evidence for a candidate after least-squares detection weights each observation according to its gain and noise, rather than trusting a deep fade as much as a strong branch.

**Why and when.** Spread a codeword when the physical channel offers distinct fades within tolerable latency. Group error/erasure models by actual coherence rather than drawing each symbol independently in a simulator. Differential methods, pilots and coding solve overlapping but distinct problems: distinguishability, estimation and redundancy.

**Worked example.** An ideal repetition code tolerates an erasure of either copy. If each copy occupies an independent fade with erasure probability 0.1, both disappear with probability 0.01. If both occupy the same perfectly correlated fade, both disappear with probability 0.1. This simple erasure model isolates the diversity gain; it says nothing about the probability that a nonerased symbol is wrong.

## Exam checks

**Q: Does equalization remove colored noise?** Not in general. Inverting the signal response transforms the noise too; a receiver may need a whitened metric or a joint equalizer/detector.

**Q: Why might averaging over unknown phase and estimating phase from the data give different decisions?** Integration credits all plausible phases with their weights; maximization credits only the best fitting phase per hypothesis. As the example with the two signs shows, a phase-invariant model can make two hypotheses indistinguishable.

**Q: Under what condition does interleaving improve a repeated-symbol erasure link?** It must cause replicas to experience less correlated erasure events. If reordering leaves the two in one fade, it adds delay without supplying diversity.
