# 6. Making coded communication practical

A good code and a practical decoder solve different problems. The encoder must turn source bits into distinguishable signals at the prescribed rate and power; the receiver must preserve the evidence needed to distinguish candidate sequences; the decoder must find a good candidate with available time and memory. A code's distance alone does not predict the resulting system.

## 6.1 From information bits to transmitted symbols

A rate-k/n encoder accepts k information bits per step and emits n coded bits. A signal mapper then associates groups of coded bits with waveforms or, in a software model, coordinates in signal space. Keep three rates separate: information bits, coded bits and channel symbols per second. If a modulation has M = 2^m points, perfect packing gives R_b = R_s × m × k/n, ignoring synchronization, padding and termination. The transmitter energy per information bit is E_b = E_s/(m × k/n) under this ideal accounting.

**Why and when.** A finite-state encoder can generate long code sequences without storing a table of every possible message. Account for framing and termination before concluding that added redundancy improved a link at fixed information throughput.

**Worked example.** Three information bits encoded at rate 1/2 produce six coded bits, or three idealized four-point symbols. Adding two termination input bits yields ten coded bits, or five symbols. At two energy units per symbol the energy per useful bit is now 10/3, not 2.

## 6.2 Preserving reliability through quantization

For equally likely signals +1 and −1 in independent Gaussian noise of variance σ², the log-likelihood ratio for +1 over −1 is L(y) = 2y/σ². A hard slicer keeps only the sign. A multilevel quantizer can keep some confidence too. The correct decoder score for an interval B is based on the probability of landing anywhere in B given the transmitted symbol, not on the density evaluated at the interval midpoint. For a Gaussian, compute the interval probability by subtracting two CDF values; for an unbounded tail use the appropriate one-sided probability.

**Why and when.** Quantization trades storage and arithmetic for information. In a sequence decoder a strongly supported observation should outweigh a weak opposing one; sign-only inputs cannot express that. Calibrate thresholds using the channel law rather than treating arbitrary quantizer labels as reliability scores.

**Worked example.** A repetition-of-three toy code sees y = (−0.1, −0.2, +0.9). The sign vote chooses −1. An unquantized maximum-likelihood decision chooses +1 because the sum is +0.6. This is a concrete information loss, not a claim that every soft decision corrects a hard-decision error.

[Try distinguishing erasures from hard decisions](../start.md#errors-and-erasures-lab).

## 6.3 Convolutional codes and their state diagrams

A binary convolutional encoder computes its outputs as XORs of the new input and selected old inputs. For example, with previous bit s and new input u, emit (u, u XOR s), then set s ← u. Draw two vertices per time slice, one for each possible state. Each branch records the input and outputs. Different histories can merge into the same state; once merged they admit the same future branches. For a memoryless channel, a path's negative log-likelihood is a sum of branch metrics. The trellis dynamic program retains the lowest-cost history entering each state; it does not greedily pick the cheapest branch across all states.

**Why and when.** A finite-state model makes sequence decoding feasible for modest memory. Track the start and end constraints and distinguish a code's free distance (separation between divergent and remerging paths) from the minimum distance of a particular terminated finite block.

**Worked example.** Starting at zero, inputs 1, 0 emit 11, 01 and return to zero. A hard receiver observes 10, 01; the distance to that path is one. The four unconstrained length-two paths emit 00|00, 00|11, 11|01, 11|10, at distances 2, 2, 1 and 3 respectively. If a known appended zero terminates the frame, only the first and third paths qualify; the one-bit difference still favors the third.

## 6.4 Searching a code tree under a computation budget

Keep the whole input history rather than merging states, and the code becomes a tree. A sequential search extends promising prefixes and backs up when the evidence deteriorates. A stack decoder ranks prefixes in a priority queue; a Fano-style method moves with thresholds. A length-aware metric is essential: ordinary likelihood products usually shrink with prefix length, so naively ranking different depths favors shallow nodes. One illustrative score adds, per time step, a log likelihood ratio against an output reference distribution and subtracts a rate-dependent bias. The bias shapes search behavior; it does not make the first terminal path found maximum likelihood for all possible implementations and stopping rules.

**Why and when.** Searching only a subset can be attractive for long constraint lengths and favorable channels, but a rare bad stretch can cause a large computation spike. For deterministic deadlines, size the budget against latency tails and define how to report exhaustion, or use a bounded-complexity alternative.

**Worked example.** At equal depth, suppose candidate prefixes have relative log scores +1.2 and +0.8. Their best next increments happen to be −1.0 and +0.9, so their extensions score +0.2 and +1.7. A greedy decoder that permanently discards the second prefix after the first step cannot recover the best two-step candidate. Prefix reordering is central, not an implementation detail.

## 6.5 Comparing the whole coded link

Measure error rates against the same channel law, information rate and energy per useful bit. Record whether errors are per bit or per frame; state whether rejected/aborted frames count and report latency percentiles or overflow probability when computation is variable. Compare hard and soft inputs using the same received observations. A reported rate with no observed errors is an upper-bound exercise, not proof of zero error; independent test frames with zero failures give an exact one-sided 95% upper bound 1 − 0.05^(1/N). Correlated frames invalidate that binomial calculation.

**Why and when.** A theoretical coding gain can disappear into overhead, quantizer loss or deadline misses. Use an end-to-end comparison when deciding whether a code change improves the service, and isolate components when diagnosing why.

**Worked example.** Suppose a decoder miscorrects 3 of 1,000 frames and aborts 7 more. A user who receives neither a trustworthy correction nor an explicit replacement sees an unsuccessful-frame rate of 1.0%, not 0.3%. Report wrong outputs and detected aborts separately because their costs can differ.

## Exam checks

**Q: Can the cheapest hard-decision path disagree with the cheapest soft-decision path?** Yes. Hard distance counts sign disagreements equally; a soft score distinguishes weak crossings from strongly contradictory samples.

**Q: Two prefixes arrive in the same state. When may the more expensive prefix be discarded?** When all future admissibility and costs depend only on state and future observations, and path scores are additive. Include any variable that violates this property in the state or reconsider pruning.

**Q: Why does low average work not establish real-time feasibility?** Rare difficult frames can exhaust queues or exceed deadlines even when typical frames are cheap. A useful benchmark includes the tail of work and a defined failure policy.
