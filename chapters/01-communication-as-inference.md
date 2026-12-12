# 1. Communication as inference

Sending a waveform is not the objective. The objective is for the receiver to recover a message, or make a useful decision about it, despite imperfect observations. The same mathematical problem turns up whether the physical carrier is voltage, light, or sound.

## 1.1 From concrete links to a statistical model

One historical shift is from studying how a waveform propagates to asking how reliably the originating message can be inferred. Deterministic circuit analysis still predicts attenuation and filtering. Probability adds what that analysis leaves out: which message was sent and which disturbance happened on this use of the channel. Start with a message set, a conditional law of the observation given the message, and a criterion of success. Otherwise the phrase “best receiver” is incomplete.

**Why and when.** For a binary sensor report, debugging the amplifier calls for voltage and bandwidth measurements. Choosing a decoding threshold calls for the distributions of the voltages produced by each report, including disturbance. Use both models if one part of the circuit is clipping and the decision is being made from its output.

**Worked example.** A receiver sees a flag with probability 0.8 when the hidden state is “alert” and 0.1 when it is “normal.” If alerts occur 1% of the time, the probability of an alert and a flag together is 0.008. False flags occur with probability 0.099. Only 0.008 ÷ 0.107 ≈ 7.5% of flags are real alerts under this model. A large likelihood ratio and a small posterior can coexist.

## 1.2 A dependency map for the book

Read the early material as a sequence of design decisions. Probability tells you how to choose from alternatives. Random-process theory tells you how point measurements relate to a whole waveform. Receiver design then asks which measurements constitute useful coordinates and what decision to make from them. The next two chapters ask how to spread messages across time and how the resulting receiver can actually be implemented. The last chapters revisit those ideas in bandpass channels and with continuous-valued sources.

**Why and when.** Follow the sequence when deriving a receiver from scratch. If the observation model is already fixed, start from the design question: what transformation preserves evidence, what signals should be offered as alternatives, or what rate and fidelity are attainable?

**Worked example.** Suppose a receiver records eight real numbers for every symbol, and all possible clean signals differ only in the first two coordinates. If the other six contain noise independent of the first two, discarding them loses no evidence about the symbol. If the noise is correlated across coordinates, apparently signal-free coordinates may help predict the noise in the first two. Dimension reduction should follow the statistical model, not just a diagram of the transmitted signals.

## 1.3 Theory as a guide to engineering choices

An optimum must specify the criterion and the constraint: for example, minimize symbol error given average power, bandwidth, delay, and a known noise law. A bound and a realizable scheme serve different jobs. A bound tells you when further tuning cannot help under the assumed constraints. A realizable scheme shows what performance a specific implementation can produce. A gap between them may be an opportunity, or it may reflect assumptions that no longer fit the system.

**Why and when.** Use a bound before optimizing parameters that cannot change the limiting factor. Use simulation and measurements to check that the assumptions behind the bound hold at the operating point.

**Worked example.** In a binary symmetric channel with crossover probability 0.1, the capacity is about 0.531 bits per use. Sending 600 information bits in 1,000 uses requires rate 0.6. A faster decoder cannot make that rate asymptotically reliable on this model. A rate of 0.5 is below capacity, but that alone does not guarantee a given frame-error target at length 1,000.

## Review: trace the decision backward

**Q.** Why could a rare alert still justify sounding an alarm at a posterior of 7.5%?

**A.** If a missed alert costs 20 units and a false alarm costs 1, silence costs 20 × 0.075 = 1.5 in expectation, versus 0.925 for sounding. Minimum expected cost is not the same as choosing the most probable state.

**Q.** What should you check before blaming the decoder for a gap between measured performance and an ideal bound?

**A.** Compare the modeled constraints with the physical ones. Channel memory, synchronization errors, finite block length, and an uneven distribution of disturbances can all invalidate an apples-to-apples comparison.
