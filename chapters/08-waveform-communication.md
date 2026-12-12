# 8. Sending a continuous-valued source

In Chapters 4–6 the receiver chooses a message from a finite set. Here the receiver instead produces an approximation to an entire source waveform. Mean-square distortion is a useful starting objective, but it assigns no special importance to e.g. a transient or a perceptually important band.

## 8.1 Linear modulation

Translating a baseband waveform to a band around a carrier lets the signal fit a bandpass channel. For double-sideband suppressed-carrier modulation, multiplying m(t) by cos(2πf_c t) makes two frequency-shifted copies at ±f_c, each scaled by one half. Multiplying the received waveform by twice the synchronized cosine and low-pass filtering recovers the original message in the noiseless example; the other terms land near twice the carrier.

**Why / when:** Choose a linear mapping when simple reconstruction and predictable superposition matter. Single-sideband representations can save occupied bandwidth for real messages but need appropriate quadrature or filtering. Carrier phase matters: with a phase offset φ, the ideal double-sideband detector output scales by cos φ. The result is zero at 90° even though the received signal contains all its energy.

**Try it.** A 2 kHz unit cosine, translated by a 30 kHz unit cosine, makes components at 28 and 32 kHz, each with amplitude 1/2. A receiver using 30 kHz but the wrong phase by 60° recovers a 2 kHz cosine of amplitude 1/2 after properly normalized mixing.

## 8.2 Twisted modulation as signal geometry

Consider representing a scalar source sample by a point on a curved path in a plane. A long path inside a bounded region can separate nearby source values more than a straight segment could at the same peak radius. Locally, a small displacement along the path obeys Δx ≈ noise_tangent / ‖s′(x)‖. Globally, nearby turns may represent very different source values. Noise that crosses between them gives a large distortion, not a small local error.

**Why / when:** Work in signal space when comparing local noise suppression with global ambiguities. Use the derivative calculation only when transitions between turns are rare. A high-SNR slope does not predict performance below the onset of those large mistakes.

**Try it.** Compare two paths in normalized coordinates: path A has local slope 1; path B has slope 4. The local approximation predicts one sixteenth the distortion variance for B. If B also jumps by about 0.8 in source units on 5% of trials, those mistakes alone contribute about 0.032 mean square. That can exceed the entire error budget of A; neither local slope nor peak amplitude settles the comparison.

## 8.3 Frequency modulation and threshold

Ideal FM writes phase as θ(t)=2πf_c t + 2πk_f∫m(u)du. The instantaneous frequency, θ′(t)/(2π), tracks f_c+k_f m(t). In a sufficiently strong received signal, amplitude normalization and a frequency discriminator recover the message; a small phase-noise perturbation is differentiated by the discriminator. Differentiation magnifies higher-frequency perturbations. Complementary pre-emphasis and de-emphasis can tailor this effect to the message spectrum.

**Why / when:** FM is a trade of occupied bandwidth and a nonlinear detection threshold for improved noise behavior in the strong-signal regime. Near the threshold, phase can become ambiguous as the noisy complex envelope approaches zero. A linear noise approximation misses the resulting large errors. A finite-bandwidth receiver also discards part of a non-bandlimited FM spectrum.

**Try it.** With a 1 kHz unit-amplitude sinusoid and 3 kHz peak deviation, the modulation index is 3. The heuristic 2(peak deviation + highest message frequency) gives about 8 kHz of occupied bandwidth; it is not a statement that all sidebands outside that band are zero.

## 8.4 Capacity is a limit, not a distortion specification

An ideal bandlimited additive white Gaussian noise channel with bandwidth B and in-band signal-to-noise power ratio γ has capacity C=B log₂(1+γ) bit/s. What that buys a waveform source depends on its statistics and distortion criterion. For an independent Gaussian source with variance σ² and squared error D, the asymptotic information rate is R(D)=½log₂(σ²/D) bit/sample for 0<D<σ², and zero for D≥σ². At f_s samples/s, compare f_s R(D) to C; this is an asymptotic separation benchmark, not a guarantee for a particular analog modulator, codec, or finite-delay system.

**Why / when:** Use the combination to test whether a proposed rate/distortion target is plausible under stated assumptions. A finite-block performance claim needs additional analysis, including allowable delay and the cost of a bad reconstruction.

**Try it.** With B=3 kHz and γ=3, C=6 kb/s. A Gaussian source at 8,000 independent samples/s could spend up to 0.75 bit/sample in the ideal benchmark. Its boundary distortion is σ²·2⁻¹·⁵ ≈ 0.354σ²; operating with a margin requires accepting more distortion. The source sample rate and channel bandwidth measure different things.

## 8.5 Pulse-code modulation: samples to codewords

PCM obtains samples, quantizes them, and represents each quantizer index with a finite bit string. Anti-alias filtering and sampling handle time resolution; choice of quantizer levels handles amplitude resolution; channel encoding protects the indices from transmission errors. Treat those as separate decisions. Under no overload and a smooth density spread over many quantizer cells, uniform-step Δ quantization has approximate mean-square error Δ²/12. This is a high-resolution model, not a general guarantee. Near clip points, overload can dominate.

**Why / when:** Use PCM when you need a repeatable digital representation suited to storage, regeneration and coding. If transmission errors are rare but large, a small wrong-index probability can still dominate distortion. Optimize protection using the importance of different indices or bits rather than treating every wrong bit as equally costly.

**Try it.** A 4-bit quantizer with range [−1,1] has 16 equal cells and Δ=1/8. The high-resolution estimate is 1/768. At 8 ksamples/s it emits 32 kb/s before overhead. Sampling faster does not fix clipping; adding bits at the same input range does not reduce overload outside [−1,1].

## Exam checks

- **Why can two modulators with the same weak-noise variance behave very differently?** One can have a substantially higher rate of threshold jumps. Report the tails or separate large and small errors.
- **What fails if a source is not independent Gaussian?** The stated per-sample rate-distortion formula no longer follows. Correlation, non-Gaussian structure or perceptual losses can change the optimum representation.
- **Which is cheaper: doubling sample rate or adding one quantizer bit?** Doubling sample rate doubles the raw rate; raising b to b+1 multiplies it by (b+1)/b. They address different constraints, so a raw rate comparison cannot substitute for checking aliasing and amplitude error separately.

## Appendix 8A companion: recovering a bandlimited waveform from samples

The appendix is cited alongside Appendix 5B in an [optics research paper on support constraints and sampling](https://citeseerx.ist.psu.edu/document?doi=571cccd3b4a521f965612d81f690b84d2dacd93e&repid=rep1&type=pdf). The note below supports the mathematical topic; it does not reconstruct the unverified original appendix title or internal headings.

For a waveform whose spectral support is contained in (−B,B), ideal samples at interval T with 1/T>2B create disjoint scaled spectral copies centered at integer multiples of 1/T. This follows by multiplying the waveform by an impulse train: multiplication in time gives convolution with a line spectrum. Passing only the central copy with unit reconstruction gain after scaling removes all images. Under the usual finite-energy conditions, this is equivalently x(t)=Σₙ x(nT) sinc(t/T−n), with sinc(u)=sin(πu)/(πu).

**Why / when:** Use this argument to distinguish reconstruction from quantization. Infinite exact sample values may determine a bandlimited signal while finite-precision samples do not. In an actual receiver, filters have transition bands and only finitely many samples are available; a guard band and interpolation error budget matter.

**Try it.** At 8 ksamples/s, real 3 and 5 kHz cosines yield identical samples: 5=8−3 and cos(2πn−3·2πn/8)=cos(3·2πn/8). Without prefiltering or knowing the input band, an interpolator cannot tell which was present. At the exact Nyquist boundary, a sine at half the sample rate can even give all zero samples; the strict inequality avoids this tone ambiguity.
