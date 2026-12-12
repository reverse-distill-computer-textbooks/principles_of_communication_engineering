# Start here

This companion to Wozencraft and Jacobs’s *Principles of Communication Engineering* (1965) builds one thread from probability to receiver design: choose what the receiver should optimize, reduce the observation to meaningful coordinates, then check whether bandwidth, energy, or uncertainty prevents the result you want.

![Two toy observations enter a whitening transform and become probabilities or an explicit tie.](diagrams/receiver-decisions.svg)

## Reading path

- Begin with Chapters 1–3 if your challenge is choosing a statistical model for a signal or noise source.
- Start at Chapter 4 if you already know covariance, conditional densities, and the Gaussian distribution. Chapter 5 asks how good any receiver can become when rate and bandwidth constrain the transmitter.
- Read Chapters 6–8 to see how finite-precision observations, fading, and a continuous-valued source change the problem. In particular, codeword error and mean squared waveform error are different objectives.

## Correlated noise lab

A detector that uses unweighted Euclidean distance ignores the covariance of its observation. In the same two-dimensional observation, the demo selects class 1 with independent noise (log-odds +0.250000), but class 0 with correlated noise (−0.972222). Changing the prior masses to 0.1 and 0.9 reverses the latter decision (+1.225002). These are exact outcomes for the fixture, not measured error rates. Look for the **whitening geometry**: Cholesky whitening accounts for correlated residuals before comparing distances; MAP then applies the prior log odds. This is a model with common positive-definite covariance, not two arbitrary class-conditional densities.

- [Python | vector MAP](examples/python/vector_map.py)
- [Rust | vector MAP](examples/rust/vector_map.rs)
- [Independent inverse oracle | Python](tests/test_vector_map.py)

## Errors and erasures lab

A missing bit says less than an unreliable hard decision. On a five-bit toy code the decoder scores mismatches only where the observation is known. With observation `00110`, mask `11110` chooses message 1 while mask `11000` honestly leaves the answer ambiguous. This small code is not the source's convolutional encoder: it illustrates why Section 6.2's quantized observation must distinguish missing evidence from evidence for zero. For a binary symmetric channel with equal priors and known erasure mask, masked distance gives maximum likelihood when 0<p<1/2. The separate exact oracle multiplies rational likelihoods instead of calculating distances.

- [Python | erasure block](examples/python/erasure_block.py)
- [Rust | erasure block](examples/rust/erasure_block.rs)
- [Independent likelihood oracle | Python](tests/test_erasure_block.py)
