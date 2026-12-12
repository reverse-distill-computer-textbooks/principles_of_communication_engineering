# 5. Trading energy, bandwidth, and delay for reliable data

Sending an isolated message and sending a stream are different jobs. A code spanning several source symbols can move the possible transmitted vectors farther apart, but it consumes time and channel dimensions. Compare designs at the same information rate, average power, bandwidth, and target error probability.

## 5.1 Account for information arriving over time

If independent equiprobable bits arrive every T_b seconds, the stream supplies R_b=1/T_b bits/s. An independent biased symbol source with probabilities pᵢ supplies H=−Σᵢpᵢ log₂pᵢ bits/symbol on average by long-block coding, not necessarily log₂ M for an M-symbol alphabet. With dependence, use the entropy rate rather than single-symbol entropy. On the transmit side, average signal energy accumulated per unit time is average power. If R_b counts information bits, E_b=P/R_b; keep the distinction between energy per information bit, energy per coded bit, and energy per signal symbol explicit.

**Why and when.** Use these conversions before comparing error curves or allocating redundancy. Extra transmitted symbols are not extra information, and a block source with bursty arrivals can violate latency requirements even if long-term rates fit.

**Worked check.** A stream delivering 2400 information bits/s uses a rate-1/2 code and one coded bit per pulse. At 24 mW the information-bit energy is 10 μJ, but each of the 4800 pulses/s averages only 5 μJ. Giving both designs 10 μJ per pulse would silently assign the coded system twice the allowed power.

## 5.2 Send bits individually or send one orthogonal pattern for a block

Uncoded antipodal signaling uses one sign per channel dimension. A k-bit block selects one of M=2ᵏ orthogonal unit vectors scaled by √(kE_b) in the simplest block-orthogonal construction. At fixed E_b and assuming white Gaussian noise, block-orthogonal codewords have squared distance 2kE_b, compared with nearest squared distance 4E_b between uncoded vectors (a one-bit flip). The comparison must also count the M−1 competitors and possible label-dependent bit errors. The orthogonal design requires M coordinates, grows exponentially in k, and delays delivery until the receiver has seen the block. In contrast, uncoded decisions consume fewer dimensions and do not wait for the whole word.

**Why and when.** Use orthogonal signaling as a baseline in power-limited cases with extra bandwidth or time, not as a universal replacement for uncoded pulses. Raw distance does not guarantee a lower error probability at a given block length.

**Worked check.** For k=4, both constructions use block energy 4E_b. The uncoded hypercube uses 4 coordinates, with nearest squared distance 4E_b. The orthogonal design uses 16 coordinates and has all pair distances squared equal to 8E_b. Transmitting both blocks in the same period requires the second design to supply four times as many real dimensions per second. At the same dimension rate it instead takes four times as long.

## 5.3 Budget finite time and bandwidth in dimensions

A real lowpass signal with spectral support approximately [−W,W] offers about 2WT real degrees of freedom in a long observation interval T. In a finite window this is an effective count, not an exact dimension: no nonzero signal is both exactly bandlimited and exactly time-limited. Counting depends on the definition of usable bandwidth, edge leakage, filtering, and whether the model uses real samples or complex envelopes. If an orthogonal M-pattern block needs M real dimensions, a rough condition for fixed T is WT≥M/2 under this convention.

**Why and when.** Use the time–bandwidth count to check whether a geometrically attractive constellation can be realized with the available time and filters. Compare designs using the same physical frequency convention; mixing complex samples and real coordinates creates easy factor-of-two errors.

**Worked check.** At W=3 kHz over T=10 ms there are roughly 60 real dimensions. An idealized M=16 codebook uses 16 and fits this preliminary count. An M=64 orthogonal codebook exceeds it and would require more time, more bandwidth, or a tolerated loss of near-orthogonality. None of these counts certifies an actual pulse design; the samples and filter masks must still be checked.

## 5.4 Choose signals that spend energy on separation

Only differences between signal vectors convey the message in white noise. Translating a codebook by its prior-weighted centroid μ leaves distances unchanged and reduces average energy by ‖μ‖². After centering, design for a combination of pairwise distance, number of near pairs, average energy, realizable dimension, and peak constraints. In at least M−1 dimensions, a regular simplex puts equal-energy M candidates at mutual inner product −E/(M−1) and attains the largest possible minimum distance among codebooks of M equally likely signals with average energy E and no other constraints. To see the bound, sum squared distances over all unordered pairs: the sum is M times the total energy of the centered vectors. The smallest pair distance cannot exceed the pair average. Simplex vectors make every pair attain that average.

**Why and when.** Use centering and the simplex bound as first checks. If dimension, peaks or labeling constrain the design, an algebraic code or structured constellation may be more useful even with a smaller minimum distance, because it simplifies the receiver or uses fewer coordinates.

**Worked check.** Orthogonal unit signals (1,0) and (0,1) are distance √2 apart. Centering produces ±(1/2,−1/2), preserving distance while reducing each signal's energy from 1 to 1/2. The common coordinate along (1,1) carried no message distinction.

## 5.5 Read capacity as an asymptotic boundary

A discrete memoryless channel has capacity C=max over input distributions of I(X;Y) bits per use. For a binary symmetric channel with crossover p, the maximizing input is uniform, with C=1−h₂(p), where h₂ is binary entropy. For an ideal AWGN link with real bandwidth W, flat two-sided noise spectral density N₀/2 and average transmit power P, C=W log₂(1+P/(N₀W)) bits/s. Equivalently a single real Gaussian coordinate with average signal-to-noise ratio ρ has capacity (1/2)log₂(1+ρ) bits. Capacity means that rates strictly below C admit arbitrarily low block error with sufficiently long suitable codes under the model. It promises neither a practical decoder nor a specified finite-delay error rate.

**Why and when.** Use C to rule out infeasible specifications and compute the gap left for coding and implementation. Do not treat raw data rate, coded-bit rate and the capacity of the interface after poorly chosen quantization as interchangeable.

**Worked check.** If W=4 kHz and P/(N₀W)=3, capacity is 8 kb/s. A 9 kb/s information rate is infeasible in the stated model, while 6 kb/s is not ruled out. At fixed P, taking W→∞ yields C→P/(N₀ ln 2), so infinite bandwidth does not yield infinite capacity. It implies the ideal wideband limiting E_b/N₀ of ln 2, about −1.59 dB, for vanishing spectral efficiency.

## 5.6 Compare how quickly error shrinks below capacity

For a fixed channel and block code length n in channel uses, the reliability function asks for the best asymptotic exponent of block error at rate R, often written in terms of −(1/n) ln P_e. A larger exponent means a steeper asymptotic decrease. An upper bound on error yields a lower bound on the exponent; a converse lower bound on error yields an upper bound on the exponent. They need not meet. A classical achievable random-coding exponent for a discrete memoryless channel with input distribution q is max over 0≤ρ≤1 of E₀(ρ,q)−ρR_nat, with E₀=−ln Σ_y [Σ_x q(x) W(y|x)^(1/(1+ρ))]^(1+ρ). Here R_nat is in nats per channel use. A bound from random coding is not the measured error of a particular implementation; pairwise estimates, exact optimizations, and finite-length simulations answer different questions.

**Why and when.** Use exponents to compare trends at fixed R below C and understand why backing off from capacity can lower the required block length. For actual latency and error targets, measure or calculate the finite-length behavior; aggregate errors also depend on decoding choices and prefactors.

**Worked check.** Hypothetical error models exp(−0.02n) and exp(−0.05n) with unit prefactors require n≥691 and n≥277 respectively to fall below 10⁻⁶. This is arithmetic on two models, not a guarantee for any code. Even if measured finite-length curves cross, the larger asymptotic exponent wins eventually if both exponent models hold.

## Appendix 5A. Why the effective dimension is about 2WT

Concentrating energy is different from imposing exact support. On a fixed time interval of length T, the integral operator that measures in-band energy has kernel K(t,s)=sin(2πW(t−s))/(π(t−s)), with diagonal value 2W. For a time-limited unit vector its quadratic form is the fraction of energy within [−W,W]. Orthogonal eigenfunctions of this operator are ranked by their concentration ratios λ. The sum of their ratios, the trace, is 2WT. This gives a useful bound even without solving for the eigenfunctions: if each element of an orthonormal family has concentration at least 1−ε, the size of that family is at most 2WT/(1−ε). An upper bound is not a constructive proof that so many well-concentrated signals exist; that requires control of the eigenvalue distribution.

**Worked check.** For W=2 kHz and T=5 ms the trace is 20. Demanding at least 95% in-band energy for each of 22 orthonormal pulses would require a sum of at least 20.9, so it is impossible. Twenty pulses are not ruled out by the trace, but their existence at that target does not follow from this estimate.

## Appendix 5B companion: sampling and truncation

The [joint citation of Appendices 5B and 8A](https://citeseerx.ist.psu.edu/document?doi=571cccd3b4a521f965612d81f690b84d2dacd93e&repid=rep1&type=pdf) supports sampling as a companion topic, but does not establish the individual appendix title or internal outline.

Sampling at interval Δ=1/(2W) lets a real waveform with ideal spectrum in [−W,W] be reconstructed from an infinite sequence of samples using shifted sinc pulses; edge-frequency pathologies such as infinite-energy tones at the band edge are not covered by this finite-energy setup. In the standard normalized convention sinc(u)=sin(πu)/(πu), the pulse sinc(t/Δ−n) is one at sample n and zero at the other integer sample times. Although exact sample recovery is possible in the ideal model, truncating an observation window drops remote pulses whose tails extend into the window, and time truncation generally creates spectral leakage.

**Worked check.** Consider an ideal bandlimited pulse whose sole nonzero sample equals 1 at n=0. A receiver retaining only n=1,2,… has all-zero retained data. Yet the true waveform at t=Δ/2 has amplitude 2/π, so zero-valued retained samples do not prove the waveform is zero within the nearby continuous-time interval.

## Review questions and answers

**Two links have the same E_b/N₀. Must they have the same capacity margin?** No. The spectral efficiency R_b/W sets P/(N₀W)=(E_b/N₀)(R_b/W). Changing the rate per hertz changes the capacity test.

**Why does an M-point orthogonal design need M coordinates but a centered simplex needs only M−1?** Orthogonal nonzero vectors are linearly independent. After subtracting their equal-weight centroid, they sum to zero and lie in a dimension-M−1 subspace, preserving distances and reducing average energy.

**A union bound is larger than one. Does that mean a code is guaranteed to fail?** No. A bound above one is vacuous because the bounded probability is already at most one; evaluate overlapping events or use a different bound.
