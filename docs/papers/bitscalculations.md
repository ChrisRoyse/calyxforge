Bits of Grounded Information
The Measurement Theory of the Calculus of Association: How Grounded
Outcomes Are Converted into Bits, How the Bits Are Estimated, Bounded and
Audited, and How Software Decides on Them
Chris Royse
CalyxCash.com · chrisroyseai@gmail.com · 10 November 2026
Abstract
The calculus of association admits an instrument, serves a meaning, sells a prediction or refuses, on
one kind of number: bits of mutual information between what a panel of frozen instruments reads and
an outcome that was observed in the world. This paper is about that number and nothing else. It gives
the complete mathematics of how a grounded observation becomes a bit count that software can act
on.
I first fix the object. A bit of grounded information is one binary question’s worth of reduction in
uncertainty about an anchored outcome 𝑌, carried by a reading 𝑅 of an atom: 𝐼(𝑅; 𝑌) = 𝐻(𝑌) − 𝐻(𝑌 ∣
𝑅). The anchor’s entropy is the budget, the data-processing inequality is the ceiling, and the quantity is
invariant to the arbitrary coordinates of an embedding space, which is why a frozen embedder with
meaningless axes can still be assayed. I then derive every estimator the running systems use, from the
formula to the constants in the code: the plug-in and partitioned-histogram estimators with their
Miller bias; the Kozachenko-Leonenko entropy and the Kraskov-Stögbauer-Grassberger and Ross
nearest-neighbour estimators in the Chebyshev metric; the finite-population subsampling root that
gives them an interval; held-out log-loss bounds of the Barber-Agakov family, including the exact error
decomposition that says when a “lower bound” is not one; the identity bound and its Fano counterpart;
the nested all-other likelihood-ratio statistic for categorical readings; and an exact-context conditional
lower bound built from Clopper-Pearson intervals and Pinsker’s inequality.
The second half is about validity and decision. Admission is a statement about conditional information,
and conditional information is where estimators fail. I state the controls that bound the apparatus
(monotonicity, known-zero, planted-positive, random-lens and label-permutation controls), prove
what each can and cannot certify, and report the production instances in which each fired, including
the November 2026 results in which a six-class anchor was shown to be too small a budget to seat five
senses and an identity anchor of 12.53 bits admitted two. I then give the decision layer: a three-way
verdict (admitted, not admitted, underpowered), the sufficiency gate and its translation into an error
floor and an error ceiling, a chain-rule certificate for a panel’s aggregate information, deficit attribution,
bits per gibibyte, and bits against a market price. Eight synthetic experiments with known ground
truth, run for this paper, reproduce the estimator behaviours the argument depends on. Every figure
from a production system is tagged measured (author-checked readback) or projected.
Keywords. mutual information; grounded information; conditional mutual information; nearestneighbour estimators; KSG; subsampling; variational bounds; usable information; Fano inequality;
Pinsker inequality; likelihood-ratio statistic; estimator validity; sufficiency gate; admission by bits;
calculus of association.
Royse · Bits of Grounded Information · 10 November 2026
2
1 Introduction
1.1 One number carries every decision
The calculus of association (Royse, 2026a) treats a frozen embedder as a measuring instrument,
calls the set of several instruments’ readings of one atom a constellation, and asserts a meaning
only when enough differentiated instruments are present. Each of those words hides a decision. Is
this instrument a second perspective or a copy of the first? Does the panel know enough about
this outcome to answer? Is the answer the corpus supports “yes”, “no”, or “the corpus cannot say”?
In the running systems every one of those decisions is taken on a single kind of quantity: a
number of bits of mutual information between a reading and a grounded outcome, together with
an interval and a record of the controls that number passed.
That design choice has a consequence that the earlier papers stated and did not develop. If bits are
the currency, then the arithmetic of bits is the foundation of the whole construction, and an error
in it is an error everywhere. A threshold of 0.05 bits means nothing unless the estimator that
produced the figure can resolve 0.05 bits at the sample size and dimension where it was run. A
sufficiency verdict means nothing unless the outcome’s entropy was computed on the same
population as the information. A refusal is only as honest as the null it was tested against. The
purpose of this paper is to write that arithmetic down completely: the definitions, the derivations,
the estimators exactly as implemented, the intervals, the failure modes, the controls and the
decision rules.
The paper is organised around one chain, which I call the measurement chain (Figure 1 and Table
1). A grounded outcome is attached to atoms and fixes an entropy budget. A frozen instrument
reads each atom, and a declared representation of that reading is what an estimator sees. An
estimator returns a point value and an interval in bits. Controls with known answers decide
whether that value is a measurement at all. Conditioning turns a standalone value into a marginal
one. A decision rule turns the marginal value into one of a small number of typed outcomes. Each
link has its own mathematics, and each link has failed at least once in production in a way the next
link caught.
Figure 1. The measurement chain. Each stage has a formal object, an estimator or rule, and a typed failure. Section
numbers refer to this paper.
Royse · Bits of Grounded Information · 10 November 2026
3
Table 1. The measurement chain and the typed outcome each stage can return.
Stage Formal object What the software computes Typed failure
Anchor outcome 𝑌 with
provenance; 𝐻(𝑌)
class counts, empirical entropy, grounding
predicate
degenerate target entropy;
ungrounded (provisional)
Reading 𝑅 = 𝑟(𝜑(𝑋)), a function
of the atom
typed slot; MaxSim landmark profile; scalar
centroid reading
degenerate input (ties, zero
norm, non-finite)
Estimate 𝐼̂(𝑅; 𝑌) and [𝐿,𝑈] nearest-neighbour, plug-in, or held-out logloss estimator; subsampling or bootstrap
interval
insufficient samples; estimator
underpowered
Validity known-zero, knownpositive, monotonicity
controls run through the same path as
candidates
gate unusable; estimate refused
Conditioning 𝐼(𝑌;𝜑𝑖
∣ 𝜑−𝑖) leave-one-out difference, nested statistic,
conditional bound
unresolved; redundant; low
signal
Decision 𝐿 ≥ 𝛿, 𝑈 < 𝛿, or neither;
𝐿Φ ≥ 𝐻(𝑌)
three-way verdict; sufficiency; deficit per
slot; bits per resource
not admitted; underpowered;
insufficient with named deficit
1.2 What a bit of grounded information is
I use the following definition throughout.
Definition 1 (grounded bit). Let 𝑋 be an atom drawn from a population, 𝑌 an outcome attached
to 𝑋 by an observation whose source is recorded and whose confidence is finite, and 𝑅 = 𝑟(𝜑(𝑋))
a deterministic reading of 𝑋 through a frozen instrument 𝜑 and a declared representation 𝑟. The
grounded information of the reading about the outcome is the mutual information 𝐼(𝑅; 𝑌),
measured in bits (logarithms to base 2). It is trusted when the anchor satisfies the grounding
predicate of Section 3.2 and provisional otherwise.
Three properties of this definition do most of the work in what follows. First, the information is
about something. A bit count with no outcome attached is not defined, so there is no such thing as
“how many bits this embedder has”; there is only how many bits it has about citation status, or
speaker identity, or which of 5,920 documents a passage came from. Second, the outcome has a
finite entropy 𝐻(𝑌), and 0 ≤ 𝐼(𝑅; 𝑌) ≤ 𝐻(𝑌). The anchor is therefore a budget, and Section 3.5
shows that a small budget caps the number of instruments that can be admitted against it
regardless of their quality. Third, 𝑅 is a function of 𝑋, so the data-processing inequality gives
𝐼(𝑅; 𝑌) ≤ 𝐼(𝑋; 𝑌). No representation, pooling rule or downstream model can raise the figure; they
can only lose some of it, and Section 4 measures how much.
1.3 Contributions
This paper makes the following contributions, each stated here once and developed in the section
named.
1. A self-contained derivation of the bit as an operational unit for software (Section 2):
entropy, mutual information, the chain rule and the data-processing inequality, with the four
operational readings that make a bit count actionable (questions saved, log-loss gained, error
bounded on both sides, and growth rate against a price).
Royse · Bits of Grounded Information · 10 November 2026
4
2. A formal account of grounding as the source of the entropy budget (Section 3): the anchor
predicate, the effect of balanced sampling on the ceiling, the oracle channel that caps
measurable information below the oracle’s own self-consistency, and a capacity bound on the
number of admissible senses per anchor.
3. The representation layer as a data-processing step with a measurable cost (Section 4):
pooled vectors, token-preserving MaxSim landmark profiles, scalar centroid readings and
random projections, with the measured loss from pooling.
4. Every estimator in the running systems, derived and matched to its implementation
(Sections 5 to 8), including the digamma numerics, the tie and duplicate refusals, and the
interval constructions. I prove an exact decomposition of the held-out log-loss gain that shows
it is a lower bound on conditional information only when the baseline model is exact, which is
the reason known-zero controls are binding rather than optional.
5. A treatment of conditional information as the hard quantity (Section 9): the leave-one-out
identity, a bounded decomposition into unique, redundant and synergistic parts, the Gaussian
closed form, the nested all-other 𝐺
2
statistic with its two opposite finite-sample failures, and
an exact-context lower bound with a stated error budget.
6. A theory of the validity controls (Section 11): what monotonicity, known-zero, plantedpositive and permutation controls each certify, why an estimator that passes all of them is still
only conditionally trusted, and the three-state verdict that separates “no information” from
“could not measure”.
7. The decision layer (Section 12): admission, sufficiency, deficit attribution, resource pricing,
guard calibration and scoring against a market, each as a rule on intervals in bits; a chain-rule
certificate that gives a valid lower bound on a whole panel’s information from one-instrument
comparisons; and a statement of what admitted bits license when a meaning is asserted.
8. Eight synthetic validations with exact ground truth (Section 13), run for this paper, and a
register of the measured bits figures from the production systems with the estimator and
sample size behind each (Section 14).
1.4 Conventions
Logarithms are base 2 and information is in bits unless a formula is marked as natural-log (nats);
one nat is 1/ln2 ≈ 1.4427 bits. Random variables are upper case, values lower case. 𝐻 is Shannon
entropy, ℎ differential entropy, 𝐼 mutual information, 𝐷(⋅ ‖ ⋅) the Kullback-Leibler divergence, 𝐻𝑏
the binary entropy function, 𝜓 the digamma function. A hat denotes an estimate. Φ = (𝜑1, … ,𝜑𝑁)
is a panel and 𝜑−𝑖
the panel without instrument 𝑖. 𝛿 = 0.05 bits is the admission floor and 𝜌max =
0.6 the redundancy ceiling; both are constants of the differentiation contract and are not tuned.
A figure tagged measured was read back from persisted output by me; it is author-checked and
has not been independently replicated unless stated. A figure tagged projected is a forward
estimate. Results from the synthetic experiments of Section 13 are measured in the same sense,
on data whose generating distribution is known. Where I describe code, I describe the assay crate
of Calyx (Royse, 2026b) and the estimator scripts of the structured-data and meaning-native
programmes at the revisions I read on 10 November 2026; a later revision may differ.
Royse · Bits of Grounded Information · 10 November 2026
5
2 The Bit as an Operational Unit
This section collects the information theory the rest of the paper uses. The results are classical
(Shannon, 1948; Cover & Thomas, 2006). I include short proofs where the proof is what a later
section depends on.
2.1 Surprisal and entropy
For a discrete outcome 𝑌 with distribution 𝑝, the surprisal of the value 𝑦 is −log2𝑝(𝑦): an event of
probability 1/2 carries one bit, an event of probability 1/8 carries three. Entropy is expected
surprisal,
𝐻(𝑌) = −∑𝑝
𝑦
(𝑦)log2𝑝(𝑦). (1)
It is zero when 𝑌 is certain and at most log2|𝒴|, attained by the uniform distribution. The unit has
a direct operational meaning. The minimum expected number of yes/no questions needed to
identify 𝑌, asked optimally, lies in [𝐻(𝑌), 𝐻(𝑌) + 1), and the per-outcome average over long
blocks converges to 𝐻(𝑌) exactly (the source-coding theorem). A three-class outcome with equal
classes has 𝐻 = log23 = 1.585 bits; a six-class outcome has at most 2.585; the identity of one
document among 5,920 has 12.53; among 109,133, 16.74. These four numbers recur below
because they are the budgets of anchors the systems actually used.
For a binary outcome with 𝑃(𝑌 = 1) = 𝑝 the entropy is the binary entropy function 𝐻𝑏(𝑝) =
−𝑝log2𝑝 − (1 − 𝑝)log2(1 − 𝑝), which is 1 at 𝑝 = 1/2 and falls quickly at the extremes: 𝐻𝑏(0.05) =
0.286 and 𝐻𝑏(0.01) = 0.081. An outcome that is almost always the same has almost nothing to be
informed about, which is why the assay refuses a binary anchor whose entropy is below 0.30 bits
(Section 3.3).
2.2 Joint and conditional entropy
For a pair (𝑅, 𝑌), the conditional entropy 𝐻(𝑌 ∣ 𝑅) = ∑𝑟 𝑝 (𝑟)𝐻(𝑌 ∣ 𝑅 = 𝑟) is the uncertainty about
𝑌 that remains, on average, after 𝑅 is seen. The chain rule is
𝐻(𝑅, 𝑌) = 𝐻(𝑅) + 𝐻(𝑌 ∣ 𝑅) = 𝐻(𝑌) + 𝐻(𝑅 ∣ 𝑌), (2)
and conditioning never increases entropy on average: 𝐻(𝑌 ∣ 𝑅) ≤ 𝐻(𝑌), with equality if and only
if 𝑅 and 𝑌 are independent.
2.3 Divergence and mutual information
The Kullback-Leibler divergence between distributions 𝑝 and 𝑞 on the same space is 𝐷(𝑝‖𝑞) =
∑𝑦 𝑝 (𝑦)log2
𝑝(𝑦)
𝑞(𝑦)
(Kullback & Leibler, 1951). By Jensen’s inequality applied to the concave
logarithm, −𝐷(𝑝‖𝑞) = ∑𝑦 𝑝 (𝑦)log2
𝑞(𝑦)
𝑝(𝑦)
≤ log2 ∑𝑦 𝑞 (𝑦) ≤ 0, so
𝐷(𝑝‖𝑞) ≥ 0, with equality if and only if 𝑝 = 𝑞. (3)
Royse · Bits of Grounded Information · 10 November 2026
6
This one inequality is the engine of every lower bound in Section 8. Mutual information is the
divergence between the joint distribution and the product of its marginals:
𝐼(𝑅; 𝑌) = 𝐷(𝑝𝑅𝑌 ‖ 𝑝𝑅 𝑝𝑌
) = ∑𝑝
𝑟,𝑦
(𝑟, 𝑦)log2
𝑝(𝑟, 𝑦)
𝑝(𝑟) 𝑝(𝑦)
. (4)
It has four equivalent forms, each of which is the basis of a different estimator in this paper:
𝐼(𝑅; 𝑌) = 𝐻(𝑌) − 𝐻(𝑌 ∣ 𝑅) = 𝐻(𝑅) − 𝐻(𝑅 ∣ 𝑌) = 𝐻(𝑅) + 𝐻(𝑌) − 𝐻(𝑅, 𝑌)
= 𝔼𝑅
[𝐷(𝑝𝑌∣𝑅 ‖ 𝑝𝑌
)]. (5)
The first form is the one a decision uses (uncertainty about the outcome, removed). The third is
what a histogram estimator computes. The second is what a nearest-neighbour estimator
computes when 𝑅 is continuous and 𝑌 discrete. The fourth is the form behind the predictive
bounds. From (3), 𝐼(𝑅; 𝑌) ≥ 0 with equality if and only if 𝑅 and 𝑌 are independent, and from the
first form 𝐼(𝑅; 𝑌) ≤ min{𝐻(𝑅), 𝐻(𝑌)} for discrete variables.
2.4 Conditional mutual information and the chain rule
The information 𝑅 carries about 𝑌 beyond what 𝑍 already carries is the conditional mutual
information
𝐼(𝑅; 𝑌 ∣ 𝑍) = 𝐻(𝑌 ∣ 𝑍) − 𝐻(𝑌 ∣ 𝑅, 𝑍) = 𝔼𝑍
[𝐷(𝑝𝑅𝑌∣𝑍 ‖ 𝑝𝑅∣𝑍 𝑝𝑌∣𝑍
)] ≥ 0. (6)
It obeys the chain rule
𝐼(𝑅1, … , 𝑅𝑁;𝑌) = ∑𝐼
𝑁
𝑖=1
(𝑅𝑖
; 𝑌 ∣ 𝑅1, … , 𝑅𝑖−1
), (7)
for any ordering of the readings. Two facts follow that the differentiation contract relies on. Every
term is non-negative, so adding a reading never lowers the true joint information:
𝐼(𝑅1, … , 𝑅𝑁; 𝑌) ≥ max
𝑖
𝐼(𝑅𝑖
; 𝑌). (8)
And the terms are not the standalone informations. Conditioning can lower a reading’s
contribution to zero (two copies of one instrument: the second term is zero) or raise it above its
standalone value (two readings that are individually uninformative and jointly decisive). Section 9
treats both.
2.5 The data-processing inequality
Proposition 1 (data processing). If 𝑌 → 𝑋 → 𝑅 is a Markov chain, that is, 𝑅 depends on 𝑌 only
through 𝑋, then 𝐼(𝑅; 𝑌) ≤ 𝐼(𝑋; 𝑌). In particular, for any deterministic 𝑔, 𝐼(𝑔(𝑋); 𝑌) ≤ 𝐼(𝑋; 𝑌), with
equality if and only if 𝑔(𝑋) is a sufficient statistic of 𝑋 for 𝑌.
Proof. Expand 𝐼(𝑋, 𝑅; 𝑌) with the chain rule in both orders: 𝐼(𝑋; 𝑌) + 𝐼(𝑅; 𝑌 ∣ 𝑋) = 𝐼(𝑅; 𝑌) +
𝐼(𝑋; 𝑌 ∣ 𝑅). The Markov property gives 𝐼(𝑅; 𝑌 ∣ 𝑋) = 0, and 𝐼(𝑋; 𝑌 ∣ 𝑅) ≥ 0, so 𝐼(𝑅; 𝑌) ≤ 𝐼(𝑋; 𝑌).
Equality holds exactly when 𝐼(𝑋; 𝑌 ∣ 𝑅) = 0, which is sufficiency. ▫
Royse · Bits of Grounded Information · 10 November 2026
7
The same argument conditional on a third variable gives the conditional form used in Section 9.7:
if 𝑈 = 𝑓(𝑅) and 𝑉 = 𝑔(𝑌) are functions of 𝑅 and 𝑌 respectively, then 𝐼(𝑈; 𝑉 ∣ 𝑍) ≤ 𝐼(𝑅; 𝑌 ∣ 𝑍). Any
information found between coarse witnesses of two variables is a lower bound on the information
between the variables themselves.
In the measurement chain the Markov chain is 𝑌 → 𝑋 → 𝜑(𝑋) → 𝑟(𝜑(𝑋)) → 𝑔(⋅): outcome, atom,
instrument reading, representation, anything computed from the representation. The proposition
says the bits can only fall along it. Two engineering rules are direct corollaries. Sufficiency must be
assessed before anything is trained, because nothing trained on the panel can exceed what the
panel carries. And a representation is to be chosen by the bits it retains, because it cannot add any.
2.6 Continuous readings and coordinate invariance
An embedding is a real vector, so the readings in this paper are continuous. For a continuous
variable the differential entropy ℎ(𝑅) = −∫ 𝑓(𝑟)log2𝑓(𝑟) 𝑑𝑟 is not invariant to units (scaling a
coordinate by 𝑎 adds log2|𝑎|) and can be negative, so on its own it is not a count of bits of
anything. Mutual information does not have this defect. It is defined for arbitrary variables as the
supremum of (4) over finite partitions of the two spaces, and for a continuous 𝑅 and discrete 𝑌 it
equals ℎ(𝑅) − ℎ(𝑅 ∣ 𝑌), in which the unit-dependent terms cancel.
Proposition 2 (coordinate invariance). If 𝑇 is a measurable bijection with measurable inverse,
then 𝐼(𝑇(𝑅); 𝑌) = 𝐼(𝑅; 𝑌).
Proof. Apply Proposition 1 to 𝑇 and then to 𝑇
−1
. ▫
This is the property that makes it legitimate to assay a frozen embedder at all. The axes of an
embedding space have no external referent: any rotation, rescaling or other invertible
reparametrisation of the space is an equally good description of the same instrument. Proposition
2 says the grounded information of the reading is the same under all of them. The bits are a
property of the instrument and the outcome, and are independent of the coordinates the
instrument happens to report in.
The proposition has an important limit, which organises Sections 4 to 6. It is a statement about the
true information. An estimator computed from 𝑛 samples is not invariant: a nearest-neighbour
estimator in the Chebyshev metric changes under rotation, a histogram estimator changes with its
bins, and both degrade with dimension. So the representation 𝑟 and the estimator must be
declared together, a figure in bits is always a figure for a named representation under a named
estimator at a stated 𝑛, and comparisons between instruments are valid only when all three are
held fixed.
2.7 Four operational readings of a bit count
A decision procedure needs to know what 𝐼(𝑅; 𝑌) = 𝑏 bits lets it do. There are four standard
answers, and the systems use all four.
Questions saved. By the first form of (5), 𝑏 is the reduction in the expected number of optimal
yes/no questions needed to determine 𝑌 once 𝑅 is known. If 𝑏 = 𝐻(𝑌) no question remains: the
reading determines the outcome.
Royse · Bits of Grounded Information · 10 November 2026
8
Log-loss gained. For any predictive distribution 𝑞(⋅∣ 𝑟) the expected log-loss is 𝔼[−log2𝑞(𝑌 ∣
𝑅)] = 𝐻(𝑌 ∣ 𝑅) + 𝔼𝑅 𝐷(𝑝𝑌∣𝑅‖𝑞⋅∣𝑅) ≥ 𝐻(𝑌 ∣ 𝑅), by (3). The best achievable log-loss with the
reading is 𝐻(𝑌 ∣ 𝑅) and without it is 𝐻(𝑌), so
𝐼(𝑅; 𝑌) = min
𝑞0
𝔼[−log2𝑞0(𝑌)] − min
𝑞
𝔼[−log2𝑞(𝑌 ∣ 𝑅)]. (9)
Information is exactly the best possible improvement in log-loss. Any particular fitted model
achieves less, which is the origin of the predictive lower bounds of Section 8.
Error bounded on both sides. Let 𝑃𝑒 be the probability that the best decision rule based on 𝑅
names the wrong value of 𝑌. Fano’s inequality (Fano, 1961) bounds it from below and the
Hellman-Raviv inequality (Hellman & Raviv, 1970; see also Feder & Merhav, 1994) from above:
𝐻(𝑌 ∣ 𝑅) ≤ 𝐻𝑏(𝑃𝑒) + 𝑃𝑒
log2
(|𝒴| − 1), 𝑃𝑒 ≤ 1⁄2 𝐻(𝑌 ∣ 𝑅). (10)
Writing the residual uncertainty as 𝐻(𝑌 ∣ 𝑅) = 𝐻(𝑌) − 𝑏, the pair says: if the panel is short of the
outcome’s entropy by a deficit Δ = 𝐻(𝑌) − 𝑏, no rule can have error below the solution of
𝐻𝑏(𝑃𝑒) + 𝑃𝑒
log2(|𝒴| − 1) = Δ, and the optimal rule has error at most Δ/2. A deficit in bits is
therefore a two-sided statement about achievable accuracy, and Section 12.2 uses it as one.
Growth against a price. If a market or reference forecaster assigns probability 𝑚(𝑦) and a model
assigns 𝑞(𝑦), the expected difference in log score, 𝔼[log2𝑞(𝑌) − log2𝑚(𝑌)], is the expected
doubling rate of capital for a bettor who stakes proportionally to 𝑞 at odds set by 𝑚 (Kelly, 1956).
It is positive only if 𝑞 carries information about 𝑌 that 𝑚 lacks. The systems report this quantity in
bits when a price exists, and withdraw a forecast when it is negative (Section 12.5).
What the two contract constants mean. These readings give the admission floor and the
redundancy ceiling concrete scale. For a balanced binary outcome, a reading that carries 𝛿 = 0.05
bits arranged as a symmetric channel supports an accuracy 𝑎 solving 1 − 𝐻𝑏(𝑎) = 0.05, which is
𝑎 ≈ 0.63: the floor is the information in a classifier that is right about 63 times in 100 on a coinflip outcome. For jointly Gaussian scalars with correlation 𝜌, 𝐼 = − 1⁄2 log2(1 − 𝜌
2
), so 0.05 bits
corresponds to |𝜌| ≈ 0.26 and the redundancy ceiling 𝜌max = 0.6 corresponds to two readings
sharing 0.32 bits. The floor is a small, real effect; the ceiling is a moderate overlap. Neither is a
statement about significance in the testing sense, and Section 11 keeps the two apart.
3 Grounding: What the Bits Are About
3.1 The anchor as a random variable
An atom is the smallest independently measured unit of a source: a sentence, an opinion, a
function, a frame, a table row. An anchor is an observation attached to an atom by something
other than the panel: a test that passed or failed when it was run, a field held by an authoritative
record, an event later coded as having happened, a recorded speaker, a settled market, a citation
another court made. Formally the anchor is a random variable 𝑌 on the same probability space as
the atom 𝑋, and the joint law of (𝑋, 𝑌) over the population of atoms is the only thing the assay ever
estimates.
Royse · Bits of Grounded Information · 10 November 2026
9
Two restrictions make 𝑌 a legitimate target. It must not be a function of any reading being assayed,
or of a sibling of the record the reading was computed from; otherwise the instrument is reading
the answer sheet and the measured information is information about itself. And it must have been
produced by a process that can be named, so that its validity can be audited separately from its
consistency (Section 3.4).
3.2 The grounding predicate and the trust tag
In the assay crate an anchor is grounded only if its source string is non-blank and its confidence is
a finite number in (0,1]. The predicate is deliberately narrower than “a label exists”, and
individual builds narrow it further: in the market-facing build a live-market proxy, whose source
is stamped as a proxy, is never grounded, and a resolved outcome is grounded only at confidence
exactly 1. Every estimate carries one of two trust tags. An estimate computed against a grounded
anchor is trusted; every other estimate is provisional, and the functions that take no anchor
argument return a provisional tag whatever the caller asks for. The tag is carried through every
downstream structure, so a sufficiency verdict or a bits report computed from provisional
estimates is itself provisional.
The tag is not a refinement of the number. A provisional estimate may be numerically excellent.
The tag records whether the number is a measurement of the world or a measurement of a
convention, and the decision layer treats the two differently: provisional bits can rank candidates
and guide what to ground next, and they cannot admit an instrument or license a served answer.
3.3 The entropy budget and how sampling changes it
The budget is 𝐻(𝑌). From class counts 𝑛1, … , 𝑛𝐶 with 𝑛 = ∑𝑐 𝑛𝑐
the assay computes the empirical
(plug-in) entropy
𝐻̂(𝑌) = −∑
𝑛𝑐
𝑛
𝐶
𝑐=1
log2
𝑛𝑐
𝑛
. (11)
The plug-in entropy is biased downward. To first order (Miller, 1955; Paninski, 2003),
𝔼[𝐻̂(𝑌)] ≈ 𝐻(𝑌) −
𝐶 − 1
2𝑛ln2
bits, (12)
which for a three-class anchor at 𝑛 = 192 is 0.0075 bits and can be ignored, and for an identity
anchor with as many classes as samples is not small at all. For that reason an identity anchor’s
entropy is never estimated: it is set to log2𝑁 by construction, because the population of
candidates is enumerated.
Three rules about the budget are enforced in code and each has a reason in the mathematics.
Minimum informative entropy. A binary anchor with 𝐻̂(𝑌) < 0.30 bits is refused as degenerate.
With so little entropy, the admission floor of 0.05 bits is a sixth of the whole budget and the
estimator’s variance is of the same order as the quantity.
Class support. The mixed nearest-neighbour estimator needs at least 𝑘 + 1 members in every
class, and an assay refuses to run at all below 50 anchored samples. A precedential-status assay in
Royse · Bits of Grounded Information · 10 November 2026
10
the legal deployment had only 12 minority-class rows and was refused before any number was
produced (measured).
Balanced sampling moves the ceiling. To give every class enough support, the categorical assay
draws a deterministic class-balanced sample (192 rows by default, at least 32 per class, at most
2,048). Balancing changes the distribution of 𝑌 and therefore its entropy: the sample entropy of a
balanced three-class draw is log23 = 1.585 bits even if the population is 90/5/5 with entropy
0.569 bits. Mutual information is not invariant to this reweighting. The quantity measured on the
balanced sample is 𝐼bal(𝑅; 𝑌), the information under a uniform prior over classes, and its ceiling is
the sample entropy. The assay therefore reports both entropies, uses the sample entropy as the
data-processing ceiling for the figures computed on that sample, and reports sufficiency as the
ratio 𝐼̂/𝐻̂sample. Figures measured under a balanced prior answer “how well does the reading
separate the classes”, which is the right question for comparing instruments, and must not be
quoted as the information available about the outcome at its natural base rate.
3.4 The oracle channel
An anchor is an observation of the world, and observations err. Let 𝑌
∗ be the true state and 𝑌 the
recorded anchor. If the recording error is independent of the atom given the truth, then 𝑋 → 𝑌
∗ →
𝑌 is a Markov chain and Proposition 1 applies twice:
𝐼(𝑅; 𝑌) ≤ 𝐼(𝑅; 𝑌
∗
), 𝐼(𝑅; 𝑌) ≤ 𝐼(𝑌
∗
; 𝑌). (13)
The second inequality is the binding one. For a binary anchor that flips with probability 𝜀
independently of everything else, 𝐼(𝑌
∗
; 𝑌) = 𝐻(𝑌) − 𝐻𝑏(𝜀), so no panel, however complete, can
show more than 1 − 𝐻𝑏(𝜀) bits against it: at 5% flip rate the ceiling is 0.714 bits, at 10% it is 0.531.
A panel that reads the truth perfectly looks insufficient against a noisy oracle, and the deficit it
shows is the oracle’s and not the panel’s.
Two properties of an oracle have to be separated. Flakiness is disagreement of the oracle with
itself on repeated invocation, and it is measurable without knowing the truth: run it again. Validity
is agreement of the oracle with the fact it claims to record, and it is not measurable from the
oracle alone. The systems carry a combined self-consistency 𝑠 = validity × (1 − flakiness) and cap
any correlation-type threshold 𝜏 at min(𝜏, 𝑠), so a guard is never asked to be more consistent than
its own reference. On the code family the test oracle was measured at self-consistency 1.0 over
300 repeated invocations (measured), which settles flakiness and says nothing about validity;
weak tests and leaked solutions are the documented ways a perfectly repeatable oracle is wrong.
A panel that matches an invalid oracle reproduces its errors with a small interval, and nothing in
the bit arithmetic can detect that. Validity is an audit of the anchor, performed outside the assay.
3.5 The anchor bounds the number of senses
The chain rule (7) turns the budget into a bound on admission.
Proposition 3 (sense capacity of an anchor). Suppose instruments are admitted in sequence
against one anchor 𝑌, each on the condition that it adds at least 𝛿 bits beyond those already
admitted. If the first admitted instrument carries 𝐼1 bits, the number 𝐾 of instruments that can be
admitted satisfies
Royse · Bits of Grounded Information · 10 November 2026
11
𝐾 ≤ 1 +
𝐻(𝑌) − 𝐼1
𝛿
. (14)
Proof. By (7), 𝐻(𝑌) ≥ 𝐼(𝑅1, … , 𝑅𝐾; 𝑌) = 𝐼1 + ∑ 𝐼
𝐾
𝑖=2
(𝑅𝑖
; 𝑌 ∣ 𝑅<𝑖) ≥ 𝐼1 + (𝐾 − 1)𝛿. ▫
The bound is loose as arithmetic and sharp as a diagnosis, because admission is decided on the
lower end of an interval and the interval does not shrink with the budget. If the estimator’s
interval half-width at the available sample size is 𝑤, a conditional gain is certifiable only if it
exceeds 𝛿 + 𝑤, and the practical capacity is 1 + (𝐻(𝑌) − 𝐼1)/(𝛿 + 𝑤).
The November 2026 admission runs on the meaning-native programme are a measured instance.
Three anchors were six-class labels, with 𝐻̂(𝑌) of 2.541, 2.540 and 2.358 bits. On two of them the
first instrument alone took 1.706 and 1.103 bits (lower bounds 1.628 and 1.042); the second
added 0.110 and 0.098 (lower bounds 0.078 and 0.068); no third candidate reached 0.05 on the
design rows. On those same two anchors the weak planted control, whose true conditional value
was about 0.156 bits, was not certified at about 780 to 1,040 evaluation rows once three
informative instruments were in the conditioning panel. The assay could not see a known 0.156-
bit signal, so it could not have seen a real 0.05-bit one. The correct reading, which I adopted on 8
November after first reporting “zero admitted”, is that the anchor was too small a budget and the
estimator too coarse at that sample size: the result is underpowered, and it says nothing for or
against any instrument. Replacing the anchor with document identity among 5,920 items (𝐻 =
12.53 bits) made the same gate usable: the weak control was recovered at 0.138 bits (interval
[0.116,0.162]) and two instruments were admitted (Section 14). The thresholds did not move. The
budget did.
The design rule that follows is general. An anchor family intended to seat 𝐾 senses must have
entropy well above 𝐼1 + (𝐾 − 1)(𝛿 + 𝑤), which in practice means high-entropy targets (identity,
multi-question grounded outcomes, fine-grained categories) and never a single few-class label.
4 Representation: What the Estimator Sees
Proposition 2 says the true information of a reading is indifferent to its coordinates. An estimator
is not. This section defines the representations the systems place between an instrument and an
estimator, and states what each costs.
4.1 Typed slots
An instrument returns one of four typed outputs for an atom: a dense vector; a sparse activation
over a learned vocabulary; a token-level matrix (one vector per token or chunk, kept as a matrix);
or an explicit absence, which is a value in its own right and never a zero vector. The assay treats
each type by a declared representation 𝑟, so the object measured is always 𝑅 = 𝑟(𝜑(𝑋)) ∈ ℝ𝑑
with 𝑑 stated.
4.2 Pooling is data processing
A document longer than an instrument’s window is read in segments. Averaging the segment
vectors into one vector is a deterministic function of the token-level reading, so by Proposition 1
Royse · Bits of Grounded Information · 10 November 2026
12
𝐼(pool(𝑆); 𝑌) ≤ 𝐼(𝑆; 𝑌), (15)
where 𝑆 is the matrix of segment readings. The inequality is strict whenever the outcome depends
on something the mean erases: which segment said it, whether two segments disagree, how
concentrated the evidence is. The loss was measured in the legal deployment by holding the
instrument and the segmentation fixed and changing only the representation: one biomedical
encoder read 0.253 bits pooled and 0.467 bits with segments preserved, a general encoder 0.291
and 0.496, a scientific-citation encoder 0.449 and 0.513 (measured, mixed nearest-neighbour
estimator, 𝑘 = 3). The two instruments that pooled the most segments lost about a fifth of a bit
each, which is four times the admission floor. Pooling can move an instrument from admitted to
rejected without any change in the instrument.
The meaning-native programme repeated the lesson from the other side. Its first assay of 38
instruments pooled whole descriptions, projected to 128 dimensions and fitted a linear probe,
and admitted between one and four instruments per anchor family. I superseded those counts as
under-readings, because each of the three steps is a data-processing step with a loss of the same
order as the margin by which the rejected instruments missed.
4.3 The MaxSim landmark profile
The representation of record for a multi-segment reading has to keep token-level structure and
still present the estimator with a vector of modest dimension. The systems use a landmark profile
built from the late-interaction similarity of Khattab and Zaharia (2020). For two atoms with unitnormalised segment matrices 𝐴 ∈ ℝ𝑎×𝑑
and 𝐵 ∈ ℝ𝑏×𝑑
, define the symmetric MaxSim
MS(𝐴, 𝐵) = min {
1
𝑎
∑max
𝑡
𝑎
𝑠=1
⟨𝐴𝑠
, 𝐵𝑡
⟩,
1
𝑏
∑max
𝑠
𝑏
𝑡=1
⟨𝐴𝑠
, 𝐵𝑡
⟩}. (16)
Each inner term asks how well every segment of one atom is matched by its best counterpart in
the other; taking the minimum of the two directions prevents a short atom from scoring highly
against a long one that merely contains it. Choose 𝐿 landmark atoms at a fixed stride through the
assay sample (𝐿 = 24 in the reference implementation). The profile of atom 𝑖 is
𝑅𝑖 =
(MS(𝑆𝑖
, 𝑆ℓ1
), … , MS(𝑆𝑖
, 𝑆ℓ𝐿
))
∥ (MS(𝑆𝑖
, 𝑆ℓ1
), … , MS(𝑆𝑖
, 𝑆ℓ𝐿
)) ∥2
∈ ℝ𝐿
. (17)
The profile is a function of the token-level reading and of the landmarks’ readings, and it uses no
label. Its dimension is 𝐿 whatever the instrument’s native dimension, which matters for two
reasons developed in Section 6: nearest-neighbour estimators lose resolution rapidly with
dimension, and instruments of different native dimension become comparable only when the
estimator sees them at the same 𝑑. The profile is still a lossy function of 𝑆, so a figure computed on
it is a lower reading of 𝐼(𝑆; 𝑌) in the sense of Proposition 1; what it buys is that the loss is the
same kind of loss for every instrument.
An instrument whose readings are one-dimensional cannot be measured this way, because the
cosine of two scalars is a sign. The reference implementation refuses such a lens with a named
code and continues with the others.
Royse · Bits of Grounded Information · 10 November 2026
13
4.4 The scalar centroid reading
Redundancy between two instruments (Section 10) is measured on a scalar summary. For
instrument 𝑚 with unit-normalised profiles 𝑅1
(𝑚)
, … , 𝑅𝑛
(𝑚)
, let 𝑐
(𝑚) be the normalised mean profile.
The centroid reading of atom 𝑖 is
𝑢𝑖
(𝑚) = ⟨𝑅𝑖
(𝑚)
, 𝑐
(𝑚)
⟩. (18)
It answers, for each atom, how typical the atom is of the sample as that instrument sees it. Two
instruments whose centroid readings rise and fall together across atoms order the sample the
same way from the centre outward. This is a coarse summary, chosen because the mutual
information between two scalars can be estimated from a few hundred points with a histogram,
while the mutual information between two high-dimensional readings cannot be estimated at all
at those sample sizes.
4.5 Random projection
Where an estimator must see a native dense reading, the assay first projects it to 𝑑
′ =
min{𝑑, max(1,2⌈log2𝑛⌉)} dimensions with a seeded matrix of independent signs scaled by 1/√𝑑
′
.
This is the binary-coin form of the Johnson-Lindenstrauss construction (Johnson & Lindenstrauss,
1984; Achlioptas, 2003), which preserves pairwise distances in expectation and, with probability
growing in 𝑑
′
, up to a small distortion. At 𝑛 = 192 the target is 16 dimensions. The projection is
deterministic given the seed, the seed is part of the report, and the projection is again a dataprocessing step: it can only lower the true information, and it is used because it lowers the
estimator’s error by more.
4.6 The reading is of what was presented
A reading is a function of the bytes given to the instrument. If every atom is truncated to its first
1,000 characters, the assay measures information in the first 1,000 characters. In the legal
deployment the first roster pass did exactly that; because every opinion opens with the same
court, docket and judge boilerplate, a scientific-citation encoder looked collapsed (all-pairs cosine
0.97 to 0.99) and ranked fifteenth. Re-measured on whole opinions with the same anchors,
estimator and sample, lane bits moved by between −0.193 and +0.086 and the ranking changed;
that encoder ranked fifth (measured). The correction is not a statistical subtlety. 𝑅 was a different
function of 𝑋 in the two passes, and Definition 1 makes the representation part of the quantity.
5 Estimating Bits I: Counting
The quantity 𝐼(𝑅; 𝑌) is a functional of an unknown joint distribution. Everything from here to
Section 9 is about recovering it from 𝑛 paired samples (𝑟𝑖
, 𝑦𝑖), and about knowing how wrong the
recovery can be. I begin with the estimators that count.
Royse · Bits of Grounded Information · 10 November 2026
14
5.1 The plug-in estimator and its bias
When both variables are discrete, with 𝐵𝑅 and 𝐵𝑌 values, replace probabilities by frequencies in
the third form of (5):
𝐼̂
plug(𝑅; 𝑌) = 𝐻̂(𝑅) + 𝐻̂(𝑌) − 𝐻̂(𝑅, 𝑌) = ∑
𝑛𝑟𝑦
𝑛
𝑟,𝑦
log2
𝑛𝑟𝑦 𝑛
𝑛𝑟⋅ 𝑛⋅𝑦
. (19)
Each plug-in entropy is biased downward by (12), the joint entropy most of all because it has the
most cells, so the plug-in mutual information is biased upward. When 𝑅 and 𝑌 are independent
and every cell has a reasonable expected count,
𝔼[𝐼̂
plug] − 𝐼 ≈
(𝐵𝑅 − 1)(𝐵𝑌 − 1)
2𝑛ln2
bits. (20)
The bias is pure arithmetic and it is not small at the sample sizes an assay uses. Two independent
readings binned into 14 cells each and observed 192 times show a plug-in information of 0.74 bits
in simulation, against 0.63 predicted by (20) and a truth of zero (measured, Section 13,
experiment E7). An estimator with this property cannot be used to decide whether a reading
carries 0.05 bits. It can be used where the bias works against the conclusion being drawn, and
Section 10 uses it for exactly that.
5.2 The likelihood-ratio identity
The plug-in estimator is a familiar statistic under another name. For a contingency table, the
likelihood-ratio statistic for independence is 𝐺
2 = 2 ∑𝑟,𝑦 𝑛𝑟𝑦 ln 𝑛𝑟𝑦 𝑛
𝑛𝑟⋅ 𝑛⋅𝑦
, so
𝐺
2 = 2𝑛ln2 ⋅ 𝐼̂
plug(𝑅; 𝑌). (21)
Under independence and with adequate expected counts, 𝐺
2
is asymptotically chi-square with
(𝐵𝑅 − 1)(𝐵𝑌 − 1) degrees of freedom (Wilks, 1938; Agresti, 2013), whose mean is the number of
degrees of freedom. Dividing by 2𝑛ln2 recovers (20). The identity gives the plug-in figure a null
distribution for free, and it is the bridge to the nested statistic of Section 9.6, where the same
quantity is computed within strata. The identity also carries the classical warning with it: the chisquare reference is unreliable when expected cell counts fall below about five (Cochran, 1954),
which is the regime a multi-instrument conditioning set reaches almost immediately.
5.3 Partitioned-histogram normalised mutual information
For two scalar readings 𝑢 and 𝑣 (the centroid readings of Section 4.4), the assay bins each into 𝐵
equal-width cells between its own minimum and maximum, computes (19) on the binned pair,
and normalises by the geometric mean of the two binned entropies:
NMI(𝑢, 𝑣) =
max{𝐻̂(𝑢𝐵) + 𝐻̂(𝑣𝐵) − 𝐻̂(𝑢𝐵, 𝑣𝐵), 0}
√𝐻̂(𝑢𝐵) 𝐻̂(𝑣𝐵)
. (22)
The normalisation puts the statistic in [0,1]: it is 1 when each binned reading determines the
other and 0 when the binned readings are empirically independent. The number of bins is 𝐵 = 10
in the engine’s ensemble assay and 𝐵 = clamp(round(√𝑛),4,32) in the reference port, which gives
Royse · Bits of Grounded Information · 10 November 2026
15
14 at 𝑛 = 192 and 32 from 𝑛 = 1,024 upward. The estimator refuses fewer than 50 pairs, nonfinite values and a constant column (zero entropy would make the ratio undefined).
Because the numerator inherits the bias (20), NMI has a floor that depends on 𝑛 and 𝐵 and has
nothing to do with the readings: two independent Gaussian scalars give a mean NMI of 0.156 at
𝑛 = 192 with 14 bins, 0.078 at 𝑛 = 1,440 with 32 bins and 0.021 at 𝑛 = 5,920 (measured,
experiment E8). The bias is in the direction of declaring redundancy, which is the conservative
direction for a ceiling. Section 10.5 returns to what a ceiling of 0.6 on this statistic does and does
not exclude.
5.4 Information in a hard decision
The logistic probe of Section 8.3 reports the information between a binary outcome and a
thresholded prediction 𝑌̂ ∈ {0,1}. This is (19) on a 2 × 2 table of held-out rows. Its bias under the
null is 1/(2𝑛testln2) bits, which is 0.019 bits on a 38-row holdout (a fifth of 192) and is one reason
the probe is reported over five seeds with a dispersion test. Because 𝑌̂ is a function of the reading,
Proposition 1 gives 𝐼(𝑌̂; 𝑌) ≤ 𝐼(𝑅; 𝑌): a thresholded probe is a lower reading by construction, and
it discards everything in the model’s confidence.
6 Estimating Bits II: Nearest Neighbours
A dense reading cannot be binned in 24 dimensions with 192 points. Nearest-neighbour
estimators avoid binning by letting the data choose the scale locally. They are the estimators of
record for admission in the reference systems.
6.1 The Kozachenko-Leonenko entropy estimator
Let 𝑟1, … , 𝑟𝑛 be samples from a density 𝑓 on ℝ𝑑
and let 𝜀𝑖 be the distance from 𝑟𝑖
to its 𝑘-th nearest
neighbour in a chosen norm. The probability mass 𝑃𝑖 of the ball of radius 𝜀𝑖 around 𝑟𝑖 has a
distribution that does not depend on 𝑓: it is the 𝑘-th order statistic of 𝑛 − 1 uniform variables, and
𝔼[ln𝑃𝑖
] = 𝜓(𝑘) − 𝜓(𝑛). If 𝑓 is roughly constant over the ball then 𝑃𝑖 ≈ 𝑓(𝑟𝑖) 𝑐𝑑 𝜀𝑖
𝑑
, where 𝑐𝑑 is the
volume of the unit ball. Taking logarithms and averaging gives an estimate of −𝔼[ln𝑓(𝑅)]
(Kozachenko & Leonenko, 1987):
ℎ̂(𝑅) = 𝜓(𝑛) − 𝜓(𝑘) + ln𝑐𝑑 +
𝑑
𝑛
∑ln
𝑛
𝑖=1
𝜀𝑖 nats. (23)
The systems use the Chebyshev (maximum) norm, ‖𝑎 − 𝑏‖∞ = max𝑗
|𝑎𝑗 − 𝑏𝑗
|, for which the ball of
radius 𝜀 is a cube of side 2𝜀 and ln𝑐𝑑 = 𝑑ln2. The implementation is (23) in that form, ℎ̂ = 𝜓(𝑛) −
𝜓(𝑘) + 𝑑 (ln2 + ln𝜀), divided by ln2 to give bits, with 𝑘 = 3. It refuses fewer than 50 samples and
refuses any sample whose 𝑘-th radius is zero, because ln0 is not a small number that can be
clipped: a zero radius means at least 𝑘 exact duplicates, and the local-constancy assumption that
justifies the estimator has failed.
Differential entropy is used on its own only inside the total-correlation estimate of Section 9.9,
where the unit-dependent terms cancel in a difference.
Royse · Bits of Grounded Information · 10 November 2026
16
6.2 The Kraskov-Stögbauer-Grassberger estimator
Estimating 𝐼 = ℎ(𝑅) + ℎ(𝑌) − ℎ(𝑅, 𝑌) by three applications of (23) would use three different
length scales and the errors would not cancel. Kraskov et al. (2004) fix the scale in the joint space
and reuse it in the marginals. For each point 𝑖, let 𝜀𝑖 be the distance to its 𝑘-th neighbour in the
joint space under the norm max{‖𝑟𝑖 − 𝑟𝑗‖∞
, ‖𝑦𝑖 − 𝑦𝑗‖∞
}, and let 𝑛𝑟(𝑖) and 𝑛𝑦(𝑖) be the numbers of
other points whose 𝑅-distance, respectively 𝑌-distance, is strictly less than 𝜀𝑖
. Then
𝐼̂
KSG(𝑅; 𝑌) = 𝜓(𝑘) + 𝜓(𝑛) −
1
𝑛
∑[𝜓(𝑛𝑟(𝑖) + 1) + 𝜓(𝑛𝑦(𝑖) + 1)]
𝑛
𝑖=1
nats. (24)
The volume terms of (23) cancel because the same cube is used in all three spaces, which is why
the maximum norm is the natural choice. The implementation computes (24) exactly, converts to
bits, and floors the average at zero. It refuses the input if any point has 𝑘 or more exact joint
duplicates.
6.3 The Ross estimator for a discrete outcome
An anchor is usually a class label, and a label has no nearest-neighbour geometry. Ross (2014)
adapts the construction by taking neighbours within the label’s own class. For point 𝑖 with label 𝑦𝑖
,
let 𝑁𝑦𝑖
be the size of its class, 𝜀𝑖
the Chebyshev distance to its 𝑘-th nearest neighbour among the
other members of that class, 𝑚𝑖
the number of other class members within 𝜀𝑖
(equal to 𝑘 unless
there are ties at the radius), and 𝑀𝑖
the number of other points of any class within 𝜀𝑖
. Then
𝐼̂
Ross(𝑅; 𝑌) = 𝜓(𝑛) +
1
𝑛
∑[𝜓(𝑚𝑖) − 𝜓(𝑁𝑦𝑖
) − 𝜓(𝑀𝑖)]
𝑛
𝑖=1
nats. (25)
The formula has a direct reading. 𝜓(𝑚𝑖) − 𝜓(𝑁𝑦𝑖
) estimates the log of the class-conditional mass
in the cube around 𝑟𝑖
, and 𝜓(𝑀𝑖) − 𝜓(𝑛) estimates the log of the unconditional mass in the same
cube. Their difference is an estimate of ln 𝑓(𝑟𝑖
∣𝑦𝑖
)
𝑓(𝑟𝑖
)
, and its average is the fourth form of (5). Where
the point’s own class dominates its neighbourhood, 𝑀𝑖 ≈ 𝑚𝑖 and the term is 𝜓(𝑛) − 𝜓(𝑁𝑦𝑖
) ≈
ln(𝑛/𝑁𝑦𝑖
), the full surprisal of the class. Where the classes are mixed in proportion, 𝑀𝑖 ≈ 𝑚𝑖 𝑛/𝑁𝑦𝑖
and the term is near zero.
The implementation of record uses inclusive counts (distance at most 𝜀𝑖
, the point itself excluded),
𝑘 = 3, and three refusals: fewer than 50 samples; any class with 𝑘 or fewer members; and any
point with 𝑘 or more exact same-class duplicates, which would make 𝜀𝑖 = 0. The raw average is
kept in double precision and may be slightly negative; the reported point value is floored at zero,
and the interval is built from the raw value (Section 7.2). The conversion to bits is a division by
ln2. A treatment of mixed distributions in which the reading itself has atoms is given by Gao et
al. (2017); the systems avoid that case by refusal.
Royse · Bits of Grounded Information · 10 November 2026
17
6.4 Digamma numerics
Every nearest-neighbour figure is a sum of digamma values, so the function has to be right at
integer arguments from 1 to 𝑛. The implementation applies the recurrence 𝜓(𝑥) = 𝜓(𝑥 + 1) −
1/𝑥 until 𝑥 ≥ 7 and then the asymptotic series
𝜓(𝑥) ≈ ln𝑥 −
1
2𝑥
−
1
12𝑥
2 +
1
120𝑥
4
, (26)
whose first omitted term is −1/(252𝑥
6
), at most 3.4 × 10−8
for 𝑥 ≥ 7. Against a reference
implementation over the integers 1 to 199 and 400 non-integer points in [0.5,50], the maximum
absolute error is 3.3 × 10−8
(measured, experiment E7), five orders of magnitude below the
admission floor after averaging.
6.5 What nearest-neighbour estimators cannot do
Three limits matter for decisions, and none of them is visible in the number an estimator returns.
Dimension. The derivation assumes the density is roughly constant across the 𝑘-th neighbour
cube. In high dimension with a few hundred points the cube is large, and coordinates that carry no
information about the outcome dilute the neighbourhood: neighbours are chosen mostly by
nuisance coordinates, the class-conditional and unconditional counts converge, and the estimate
falls toward zero whatever the truth. In a synthetic three-class problem with a true information of
0.645 bits carried by one coordinate, the Ross estimator at 𝑛 = 192 returns 0.655 bits when the
reading is that coordinate alone, 0.601 with seven added noise coordinates, 0.455 with twentythree and 0.151 with 239 (measured, experiment E1; Figure 2). Quadrupling the sample to 768
moves the 240-dimensional figure only to 0.190. The error is a downward bias, it is large, and
more samples of the available order do not repair it. This is the reason for a fixed, lowdimensional profile (Section 4.3), and it is the mechanism behind the monotonicity violation of
Section 11.1.
Strong dependence. In the opposite regime, where the reading nearly determines the outcome,
the local-constancy assumption fails differently, and the sample size needed for an accurate
nearest-neighbour estimate grows exponentially with the true information (Gao et al., 2015).
No distribution-free certificate above log𝑛. McAllester and Stratos (2020) show that any
estimator that returns a high-confidence lower bound on mutual information without
assumptions on the distribution cannot certify more than a quantity of order log𝑛 from 𝑛 samples.
For scale, log2192 = 7.6 bits and log25,920 = 12.5 bits. An anchor with more entropy than log2𝑛
cannot be shown sufficient by any assumption-free method at that sample size, and claims of
many bits from few samples should be read as claims about a model.
Royse · Bits of Grounded Information · 10 November 2026
18
Figure 2. Experiment E1. The Ross estimator (𝑘 = 3, Chebyshev metric) on a three-class problem whose true
information is 0.645 bits, carried by one coordinate; the remaining 𝑑 − 1 coordinates are independent noise.
Points are means over 12 draws, bars one standard deviation. The estimate is accurate at 𝑑 = 1 and biased
downward as nuisance dimension grows, at every sample size shown.
7 Intervals a Gate Can Act On
A decision rule compares a lower bound with a floor, so a point estimate is half of a measurement.
This section derives the intervals.
7.1 Why the ordinary bootstrap fails here
The bootstrap of Efron (1979) resamples 𝑛 points with replacement, which places duplicates in
almost every resample: the expected number of distinct points is 𝑛(1 − 𝑒
−1
) ≈ 0.632𝑛. A nearestneighbour estimator given duplicates sees neighbours at distance zero. With 𝑘 = 3, any point
drawn four or more times has a zero 𝑘-th radius, and the estimate is undefined or, if the zero is
clipped, arbitrary. The engine carries a regression test that reproduces this pathology on a 192-
row draw and confirms that the corrected sampler produces only distinct rows. Every nearestneighbour interval in the systems is therefore built from subsamples drawn without replacement.
7.2 The subsampling root with finite-population correction
Subsampling (Politis & Romano, 1994; Politis et al., 1999) is valid under weaker conditions than
the bootstrap: it requires only that the estimator, centred and scaled, has a limiting distribution.
Let 𝜃̂
𝑛 be the raw estimate on all 𝑛 points and 𝜃̂𝑚
(𝑏)
the estimate on the 𝑏-th subsample of size 𝑚 <
𝑛 drawn without replacement. For a statistic that is asymptotically an average of per-point terms
with variance 𝜎
2
, the difference between a subsample estimate and the full-sample estimate has
variance
Var (𝜃̂𝑚
(𝑏) − 𝜃̂
𝑛) ≈ 𝜎
2 (
1
𝑚
−
1
𝑛
) =
𝜎
2
𝑚
(1 −
𝑚
𝑛
) , (27)
Royse · Bits of Grounded Information · 10 November 2026
19
because the subsample is part of the sample; the factor (1 − 𝑚/𝑛) is the finite-population
correction. The root
𝑇𝑏 = √
𝑚
1 − 𝑚/𝑛
(𝜃̂𝑚
(𝑏) − 𝜃̂
𝑛) (28)
therefore has approximately the distribution of √𝑛 (𝜃̂
𝑛 − 𝜃). With 𝑞0.025 and 𝑞0.975 the empirical
quantiles of 𝑇1, … , 𝑇𝐵, inverting gives the 95% interval
[ 𝜃̂
𝑛 −
𝑞0.975
√𝑛
, 𝜃̂
𝑛 −
𝑞0.025
√𝑛
]. (29)
The implementation uses 𝐵 = 999 subsamples from a seeded generator. Because a reversepercentile interval need not contain the point it was built around, the reported band is the convex
hull of the interval and the raw point, then floored at zero. If even the upper end is negative the
estimate is refused as lying outside the domain of mutual information.
7.3 Choosing the subsample size
The subsample must be small enough for the theory (𝑚/𝑛 → 0) and large enough that every class
keeps more than 𝑘 members, or (25) is undefined on the subsample. The number of members of a
class of size 𝑁𝑐
in a subsample of size 𝑚 is hypergeometric, and by a union bound the probability
that some class falls to 𝑘 or fewer is at most
𝑝fail(𝑚) = ∑
𝐶
𝑐=1
∑
(
𝑁𝑐
𝑠
)(
𝑛−𝑁𝑐
𝑚−𝑠
)
(
𝑛
𝑚
)
𝑘
𝑠=0
. (30)
The plan takes the smallest 𝑚 in [max(⌈𝑛
2/3
⌉, 𝑘 + 2), ⌊𝑛/2⌋] with 𝑝fail(𝑚) ≤ 0.01, evaluating the
binomial coefficients through the log-gamma function to avoid overflow. A drawn subsample that
still violates class support is redrawn, at most eight times; the count of rejected draws is kept and
bounded as a reproducibility invariant. For a balanced three-class sample of 192 the plan gives
𝑚 = 34. If no admissible 𝑚 exists the interval, and with it the estimate, is refused.
7.4 A construction that under-covers
The continuous estimator (24) uses an earlier interval: 𝑚 = ⌊4𝑛/5⌋, and the percentile endpoints
of the subsample estimates pulled toward the point by √𝑚/𝑛. By (27) the subsample deviations at
this 𝑚 have standard deviation 𝜎
√𝑚
√1 − 𝑚/𝑛, so after scaling by √𝑚/𝑛 the interval has half-width
proportional to 𝜎
√𝑛
√1 − 𝑚/𝑛: it is narrower than it should be by the factor √1 − 𝑚/𝑛 = 0.45 at
𝑚 = 0.8𝑛. Simulation agrees. On the three-class problem at 𝑛 = 192, over 250 independent
samples, the root interval (29) covered the true value 92.4% of the time at a mean width of 0.324
bits; the percentile construction covered 67.2% at a mean width of 0.163 bits, a width ratio of 0.50
against the 0.45 predicted (measured, experiment E6). I report this as a property of the code at
the revision I read. The percentile form is used for the continuous estimator and for the totalcorrelation and transfer-entropy diagnostics built on it, none of which decides admission; the
categorical assay that produces admission figures uses the root interval. Aligning the continuous
Royse · Bits of Grounded Information · 10 November 2026
20
path with (28)-(29) is open work, and until it is done those intervals should be read as roughly
half their proper width.
7.5 Seed reliability for fitted estimators
An estimator that fits a model (Section 8) has a second source of variation: the split. The logistic
probe is run on five fixed seeds, each with its own group-disjoint 80/20 split. With seed estimates
𝑏1, … , 𝑏5, mean 𝑏‾ and sample standard deviation 𝑠, the reported interval is Student’s (1908),
𝑏‾ ± 𝑡0.975, 4
𝑠
√5
, 𝑡0.975, 4 = 2.776, (31)
floored at zero. The estimate is marked unresolved when 𝑠 ≥ |𝑏‾|, and admission requires at least
five seeds and a resolved estimate. The interval treats the seeds as independent, which they are
not (the splits overlap), so it is a dispersion check more than a confidence statement; its role is to
stop a single lucky split from being reported as a measurement.
7.6 Intervals on per-row gains
The predictive estimators of Section 8 produce a gain for every held-out row. Their interval is a
bootstrap over rows of the mean gain: 999 resamples and the 5th percentile as a one-sided lower
bound in the six-class assay, 2,000 resamples and the 2.5th and 97.5th percentiles in the identity
assay. When rows are not independent (windows of one document, queries of one actor) the
resampling unit is the cluster, and the leave-one-sense-out comparison of Section 14 resamples
documents for that reason. A row bootstrap on clustered rows gives an interval that is too narrow
by the square root of the design effect, which is the single most common way a conditional gain is
over-certified.
7.7 Exact intervals for counts
Where the evidence is a count, no asymptotics are needed. The Clopper-Pearson interval (Clopper
& Pearson, 1934) for a binomial proportion with 𝑥 successes in 𝑛 trials at level 𝛼 is
[ Beta−1
(𝛼⁄2 ; 𝑥, 𝑛 − 𝑥 + 1), Beta−1
(1 − 𝛼⁄2 ; 𝑥 + 1, 𝑛 − 𝑥) ], (32)
with the lower end 0 at 𝑥 = 0 and the upper end 1 at 𝑥 = 𝑛. Its coverage is at least 1 − 𝛼 for every
𝑛 and every true proportion. The exact-context bound of Section 9.7 is built entirely from intervals
of this kind, with the error budget divided among them by a Bonferroni allocation (Dunn, 1961).
8 Estimating Bits III: Prediction
The second reading of Section 2.7 says information is the best achievable gain in log-loss. A fitted
model achieves some of that gain on held-out data, and what it achieves is a statement about
information that needs no density estimate.
Royse · Bits of Grounded Information · 10 November 2026
21
8.1 The Barber-Agakov bound
Let 𝑞(𝑦 ∣ 𝑟) be any conditional distribution, fitted on data independent of the evaluation sample.
By (3),
𝔼[log2𝑞(𝑌 ∣ 𝑅)] = −𝐻(𝑌 ∣ 𝑅) − 𝔼𝑅 𝐷(𝑝𝑌∣𝑅 ‖ 𝑞⋅∣𝑅) ≤ −𝐻(𝑌 ∣ 𝑅),
so (Barber & Agakov, 2003)
𝐼(𝑅; 𝑌) ≥ 𝐻(𝑌) + 𝔼[log2𝑞(𝑌 ∣ 𝑅)]. (33)
The gap is exactly the expected divergence between the true posterior and the model. The righthand side is what a model class can extract, which Xu et al. (2020) formalise as usable information
under computational constraints; it is the relevant quantity when the question is what a bounded
downstream learner can do with a reading. Estimated on held-out rows, the bound is an average
of per-row terms and has an ordinary sampling interval.
8.2 The conditional gain and its exact error
For admission the quantity is conditional. With a panel reading 𝑍 and a candidate 𝑋, fit two
models on the same training folds, 𝑞1(𝑦 ∣ 𝑧, 𝑥) and 𝑞0(𝑦 ∣ 𝑧), and define the per-row held-out gain
𝑔𝑖 = log2𝑞1(𝑦𝑖
∣ 𝑧𝑖
, 𝑥𝑖) − log2𝑞0(𝑦𝑖
∣ 𝑧𝑖). (34)
Proposition 4 (decomposition of the held-out gain). For fixed models 𝑞0 and 𝑞1,
𝔼[𝑔] = 𝐼(𝑋; 𝑌 ∣ 𝑍) − 𝔼𝐷(𝑝𝑌∣𝑍,𝑋 ‖ 𝑞1)
⏟
joint-model error
+ 𝔼𝐷(𝑝𝑌∣𝑍 ‖ 𝑞0
)
⏟
baseline-model error
. (35)
Proof. 𝔼[log2𝑞1] = −𝐻(𝑌 ∣ 𝑍, 𝑋) − 𝔼𝐷(𝑝𝑌∣𝑍,𝑋‖𝑞1) and 𝔼[log2𝑞0] = −𝐻(𝑌 ∣ 𝑍) − 𝔼𝐷(𝑝𝑌∣𝑍‖𝑞0) .
Subtract and use (6). ▫
The proposition is the most important single fact about predictive admission. The expected gain is
a lower bound on the conditional information only if the baseline error is zero. A poor baseline
model inflates the gain: if 𝑞0 fails to extract from 𝑍 what 𝑞1 extracts from (𝑍, 𝑋) because 𝑋 is an
easier encoding of the same information, the candidate is credited with bits it does not add. A poor
joint model deflates it. Both errors are divergences, both are non-negative, and they enter with
opposite signs, so the sign of the net error is not known in advance.
Two consequences shape the implemented estimators. First, the two models must be fitted by the
same procedure with the same capacity on nested inputs, so that the baseline error is not
systematically larger than the joint error. Second, and whatever the procedure, the estimator
must be run on candidates whose conditional information is known to be zero: an estimator that
reports a positive lower bound for a copy of a panel member has a baseline error in excess of its
joint error on that population, and its figures for real candidates are not bounds. This is the reason
the known-zero controls of Section 11.2 gate the estimator’s use, and the reason they are not a
formality.
When there is no panel, 𝑞0 is the empirical class prior of the training fold. The baseline error is
then the divergence between the true prior and the training-fold prior, which is of order (𝐶 −
Royse · Bits of Grounded Information · 10 November 2026
22
1)/(2𝑛train) nats and negligible, so the unconditional gain is a lower bound in expectation up to
that term.
8.3 The logistic probe
The engine’s ensemble assay uses the simplest instance. For a binary outcome it fits an 𝐿2-
regularised logistic regression on each seed’s training fold by full-batch gradient descent,
thresholds the held-out predictions at one half and reports the 2 × 2 information of Section 5.4.
Four details make the figure reproducible and the comparison between panels fair.
Block conditioning. Each instrument’s reading is a block of features, divided by a scale fitted on the
training fold only, so no block dominates by its units and no held-out row influences its own
features.
Group holdout. Rows that share a group identifier (a document, a case, an actor) are kept on one
side of the split. Without this, near-duplicate rows straddle the split and the probe measures
memory.
A step size from the smoothness bound. The Hessian of the mean logistic loss is bounded by
1⁄4 𝜆max(
1
𝑛
∑𝑥𝑖𝑥𝑖
⊤
), and with 𝐵 blocks each scaled to at most unit norm this is at most 0.25𝐵;
adding the ridge 𝜆 = 10−4 gives a smoothness constant 𝐿 ≤ 0.25𝐵 + 𝜆, and the step is 𝜂 =
min{0.35, 0.95/𝐿}, inside the range that guarantees descent.
Convergence as evidence. The fit stops when the largest relative parameter change is at most 10−3
at a checkpoint, within 2,048 iterations. A fit that does not converge is not scored: the estimate is
refused as underpowered, and the iteration count and final change are stored with the report.
Marginal value is then a difference of two panel fits (Section 9.3), and the probe is required to
recover a planted signal before any of its verdicts count (Section 11.3).
8.4 Cross-fitted posterior stacking
The six-class assay of the meaning-native programme needed more resolution than a
concatenated-feature regression gives. In its stacked form, stage one turns each instrument’s 24-
dimensional profile into a six-dimensional vector of class log-posteriors, by a multinomial logistic
regression whose regularisation is chosen by inner three-fold log-loss, fitted out-of-fold on the
training rows (inner five folds) and refitted on all training rows for the test rows. Stage two fits
the same kind of regression on the concatenated stage-one readings of the panel, with and
without the candidate, and (34) is evaluated on outer-fold test rows. A panel member then costs
six coordinates in stage two where it cost twenty-four, and each instrument’s reading is learned
once per fold and reused by every panel and candidate. A variant adds the posteriors themselves
to the log-posteriors so that stage two can represent a saturating posterior.
Gains are averaged per row over five cross-fitting seeds before one paired bootstrap, and the 5th
percentile is the lower bound. The variant used was not chosen on real data. Five variants were
run on eighteen synthetic instances (two panel regimes, three sample sizes, three seeds) with the
selection rule fixed in advance: a variant is eligible only if its lower bound is below 0.05 on every
known-zero case of every instance, and among eligible variants the one with the highest median
Royse · Bits of Grounded Information · 10 November 2026
23
lower bound on the weak planted control is chosen. The choice was written to a file whose hash
the real assay must match before it runs.
An audit against cases with analytically known answers (measured, 31 October 2026) is
summarised in Table 2. Every estimate sits at or below its truth and every lower bound below its
estimate. The stacked form recovers 85 to 90% of the true conditional information; the singleregression form recovers as little as a third when the conditioning panel is strong, which is the
deflation term of Proposition 4 made visible.
Table 2. Held-out conditional-gain estimators against exact answers (measured, author-checked; Gaussian truths
from exact class posteriors by Monte Carlo with 200,000 draws).
Case True bits
Stacked estimate (lower
bound)
Single-regression
estimate (lower bound)
Candidate is a copy of a panel member 0 lower bound at most 0.002 0.000
Candidate carries nothing, 𝑛 = 2,500 0 −0.011 (−0.016) −0.037
Gaussian, weak panel, 𝑛 = 2,500 0.825 0.739 (0.696) 0.725 (0.664)
Gaussian, weak panel, 𝑛 = 781 0.667 0.628 (0.561) 0.436 (0.295)
Gaussian, strong panel (𝐼(𝑍; 𝑌) = 2.12), 𝑛 =
2,500
0.145 0.124 (0.106) 0.048 (0.004)
Perfect candidate, uniform six-class outcome 2.585 2.583 plug-in 2.585
8.5 The identity bound
When the anchor is identity among 𝑁 enumerated items, the outcome is uniform and its entropy is
exactly log2𝑁. Each item is split into two halves that share no text; one half is the query and the
other the key. For instrument 𝑘, 𝑆𝑖𝑗
(𝑘)
is the MaxSim (16) between query 𝑖 and key 𝑗, standardised
within each row. A panel 𝑃 scores candidate 𝑗 for query 𝑖 by ∑𝑘∈𝑃 𝑤𝑘 𝑧𝑖𝑗
(𝑘)
and predicts through a
softmax over all 𝑁 candidates. The weights are fitted on one half of the queries and scored on the
other, in both directions, over five fold seeds. The per-query quantity is
𝑞𝑖(𝑃) = log2𝑁 + log2
exp (∑𝑘∈𝑃 𝑤𝑘 𝑧𝑖𝑖
(𝑘)
)
∑ exp 𝑁
𝑗=1
(∑𝑘∈𝑃 𝑤𝑘 𝑧𝑖𝑗
(𝑘)
)
. (36)
This is (33) with 𝐻(𝑌) = log2𝑁 known exactly and a uniform baseline that is exactly right, so by
Proposition 4 its expectation is a true lower bound on the information the panel’s readings carry
about which item was presented, with no baseline term to worry about. It belongs to the
contrastive family of van den Oord et al. (2018) and Poole et al. (2019), with the difference that
the candidates are the whole population and not a random batch, so there is no sampling of
negatives to bias it. It can never exceed log2𝑁. The conditional gain of a candidate 𝑐 is the mean
over held-out queries of 𝑞𝑖(𝑃 ∪ {𝑐}) − 𝑞𝑖(𝑃), with a query bootstrap for the interval; here both
terms are valid lower bounds on their own quantities, but their difference is again subject to
Proposition 4 and is gated by controls.
Royse · Bits of Grounded Information · 10 November 2026
24
The estimator has one deliberate restriction and it is a real limit: each instrument enters through
one weight on one scalar similarity. Information that lives in an interaction between instruments
(one is reliable exactly where another is unsure) is invisible to it. A candidate it does not admit
may still add bits a richer model could find. Section 15 lists this as open.
8.6 The Fano route
For identity there is a second estimate that needs no probabilities at all. If a panel names the right
item among 𝑁 with error probability 𝑃𝑒
, then by (10) with 𝐻(𝑌) = log2𝑁,
𝐼(Φ; 𝑌) ≥ log2𝑁 − 𝐻𝑏(𝑃𝑒) − 𝑃𝑒
log2(𝑁 − 1) ≥ (1 − 𝑃𝑒)log2𝑁 − 𝐻𝑏(𝑃𝑒). (37)
A panel that resolves every query among 109,133 opinions carries at least log2109,133 = 16.74
bits about identity, and where an exact-recall gate is already part of the publication path this
figure is a by-product.
The error probability in (37) is a population quantity, and a gate observes it on a finite set of heldout queries. Zero errors in 𝑄 independent queries do not show 𝑃𝑒 = 0; they show, at confidence
1 − 𝛼, that 𝑃𝑒 ≤ 𝑝‾ = 1 − 𝛼
1/𝑄, which is the upper end of (32) at 𝑥 = 0 and is close to 3/𝑄 at 𝛼 =
0.05. Because the right-hand side of (37) decreases in 𝑃𝑒 on the range of interest, the certified
figure is
𝐼(Φ; 𝑌) ≥ (1 − 𝑝‾)log2𝑁 − 𝐻𝑏(𝑝‾) with confidence 1 − 𝛼. (38)
As an illustration of the arithmetic, zero errors on 63 held-out queries among 109,133 items give
𝑝‾ = 0.046 and certify 15.69 of the 16.74 bits; 1,000 error-free queries certify 16.66. The number
of queries, and not only the size of the candidate set, sets how much of the capacity is
demonstrated. The Fano figure is weaker than the log-loss figure whenever the model is uncertain
but informative, because it discards the ranking of every candidate except the first. On a synthetic
identity problem with 2,048 items the exact information, the held-out log-loss bound and the Fano
figure are 10.69, 10.71 and 10.06 bits at 94% top-1 accuracy, and 4.89, 4.92 and 1.41 bits at 19%
accuracy (measured, experiment E4; the log-loss bound is a bound in expectation and sits within
sampling error of the exact value). The production identity assay shows the same ordering: 6.72
bits by log-loss and 3.73 by Fano for the admitted panel.
8.7 Planted signals: calibrating what an estimator can see
A positive control is a candidate whose information is known by construction. Two kinds are used.
For a binary anchor the probe is given one extra feature equal to +1 for one class and −1 for the
other. That feature carries all 𝐻(𝑌) bits. The probe must recover at least half of them, or every
verdict from it is refused as underpowered; a sufficiency verdict in particular requires a passing
calibration attached to the estimate.
For the identity anchor a planted score matrix 𝑧𝑖𝑗 = 𝑑 ⋅ 𝟏[𝑖 = 𝑗] + 𝜉𝑖𝑗 with independent standard
normal 𝜉 is used. The correct candidate’s score is drawn from 𝒩(𝑑, 1) and each wrong one from
𝒩(0,1), and the divergence between the two is
Royse · Bits of Grounded Information · 10 November 2026
25
𝐷(𝒩(𝑑, 1) ‖ 𝒩(0,1)) =
𝑑
2
2ln2
bits, (39)
which is 2.89 bits at 𝑑 = 2 and 0.18 bits at 𝑑 = 0.5. These are the standalone planted values. The
conditional value given an informative panel is lower by construction, so recovery below the
planted figure is expected; what the gate requires is that the lower bound of the recovered
conditional gain clears the floor for both strengths. The weak control sits a small multiple above
the floor on purpose. An estimator that cannot see a planted 0.18-bit signal has no standing to
report that a real candidate adds less than 0.05.
9 Conditional Information: The Hard Quantity
9.1 Why admission is conditional
An instrument is a second perspective exactly when it tells the system something about the
outcome that the instruments already seated do not. By the chain rule (7) that quantity is 𝐼(𝑌; 𝜑𝑖
∣
𝜑−𝑖), and it is not recoverable from standalone figures. The two extreme cases fix the idea.
Redundancy. If 𝜑2 is an invertible function of 𝜑1, then 𝐼(𝜑2; 𝑌) = 𝐼(𝜑1; 𝑌) and 𝐼(𝜑2; 𝑌 ∣ 𝜑1) = 0.
Five such instruments have five large standalone figures and one perspective.
Synergy. Let 𝐴 and 𝐵 be independent fair bits and 𝑌 = 𝐴 ⊕ 𝐵. Then 𝐼(𝐴; 𝑌) = 𝐼(𝐵; 𝑌) = 0 and
𝐼(𝐴; 𝑌 ∣ 𝐵) = 1 bit. Each instrument alone fails any standalone floor, and together they determine
the outcome.
The signed difference between the two kinds of overlap is the interaction information of McGill
(1954), 𝐼(𝐴;𝐵) − 𝐼(𝐴;𝐵 ∣ 𝑌), positive when redundancy dominates and negative when synergy
does; the engine estimates it with (24) and labels a triple redundant, synergistic or unclear
according to whether the interval lies above zero, below zero or across it. The practical conclusion
is that admission by standalone bits is wrong in both directions: it seats copies and it rejects the
members of a synergistic pair. The contract therefore states its floor on the conditional term, and
the remainder of this section is about estimating that term.
9.2 The redundancy-discounted roster
The first roster rule used in production, and the one that seated the fifteen lanes of the legal panel,
is a screen that needs no conditional estimate. With standalone bits 𝑏𝑖
(mean over anchors) and
pairwise redundancy 𝜌𝑖𝑗 ∈ [0,1] from (22), lanes are added greedily by the score
𝑠𝑖 = 𝑏𝑖 (1 − max
𝑗∈kept
𝜌𝑖𝑗) , admit while 𝑠𝑖 ≥ 𝛿 and max
𝑗∈kept
𝜌𝑖𝑗 ≤ 𝜌max. (40)
The score is a heuristic for the conditional term: it equals the standalone figure for a lane
unrelated to the roster and zero for a lane that duplicates a member. It is exact in neither
intermediate case and it cannot see synergy at all. I retain it as a diagnostic and as the historical
record of how that roster was chosen, and I do not describe it as a measurement of conditional
information. In the reference port its output is labelled a reference roster, with the scientific
admission field left empty.
Royse · Bits of Grounded Information · 10 November 2026
26
9.3 Leave-one-out marginal value
The chain rule gives an identity with no approximation in it:
𝐼(𝑌;𝜑𝑖
∣ 𝜑−𝑖) = 𝐼(𝑌; Φ) − 𝐼(𝑌;𝜑−𝑖). (41)
The engine’s ensemble assay estimates both terms with the same estimator (the multi-seed probe
of Section 8.3 on the full panel and on the panel without lens 𝑖) and reports the difference floored
at zero. The interval is propagated conservatively from the two intervals,
[ max(𝐿Φ − 𝑈−𝑖
, 0), max(𝑈Φ − 𝐿−𝑖
, 𝑚̂𝑖
) ], (42)
which ignores the positive correlation between the two estimates and is therefore wider than
necessary. The identity is exact for the true quantities and is only as good as the estimator for the
estimated ones: a difference of two figures that each carry the dimension bias of Section 6.5 or the
model error of Proposition 4 inherits both, and the two errors need not cancel. This is the form in
which the monotonicity control of Section 11.1 is most useful, since a negative difference is
impossible for the truth and is immediately diagnostic for the estimate.
9.4 A bounded decomposition
For reporting, each lens’s information is split into three non-negative parts by a rule that uses
only quantities already estimated:
unique𝑖 = 𝑚̂𝑖
,
redundant𝑖 = max(𝑏𝑖 − 𝑚̂𝑖
, 0),
synergistic𝑖 = max
𝑗≠𝑖
max(𝑏𝑖𝑗 − max(𝑏𝑖
, 𝑏𝑗), 0),
(43)
where 𝑚̂𝑖
is the leave-one-out value, 𝑏𝑖
the solo figure and 𝑏𝑖𝑗 the figure for the pair. This is a
decision surrogate and is labelled as one in the stored card. It is not the partial information
decomposition of Williams and Beer (2010), which requires a choice of redundancy measure and
is not identifiable from these three numbers; in particular the three parts need not sum to
anything meaningful. Its use is to explain a verdict: a lens with large solo bits and small unique
bits is redundant with the panel; a lens with small solo bits and a large synergy term is one half of
a pair and should be judged with its partner.
A lens is kept when its marginal value is at least the floor and its redundancy is at most the ceiling,
retired when both conditions fail, and parked when exactly one does. Parking is a real third
outcome: signal with high redundancy asks for inspection of the pair terms, and low signal with
low redundancy asks for better anchors.
9.5 The Gaussian closed form
For scalar readings under a joint Gaussian model the conditional information has a closed form in
the partial correlation 𝜌𝑥𝑦⋅𝑧
:
𝐼(𝑋; 𝑌 ∣ 𝑍) = − 1⁄2 log2(1 − 𝜌𝑥𝑦⋅𝑧
2
). (44)
Royse · Bits of Grounded Information · 10 November 2026
27
It follows from the Gaussian entropy ℎ = 1⁄2 log2((2𝜋𝑒)
𝑑detΣ) and the fact that the conditional
variance of 𝑋 given (𝑌, 𝑍) is (1 − 𝜌𝑥𝑦⋅𝑧
2
) times its conditional variance given 𝑍. With several
controls the partial correlation is read from the inverse covariance matrix Ω as −Ω𝑥𝑦/√Ω𝑥𝑥Ω𝑦𝑦.
The engine computes (44) with a test of the partial correlation at level 0.05 and refuses the
degenerate case 𝜌
2 → 1, where the expression is unbounded. It is exact under its assumption and
blind outside it: a purely non-linear dependence has zero partial correlation. It is used as an oracle
for testing other estimators and for scalar series, not for admission of embedders.
9.6 The nested all-other statistic
When readings are categorical the conditional information has an exact likelihood form. Let lens 𝑋
take values in three frozen bins (tertile cuts fixed on training data), let 𝑌 be binary, and let 𝑍 be
the exact tuple of the bins of every other present lens. Within a stratum 𝑍 = 𝑧 write 𝑛𝑥𝑦𝑧 for the
cell counts and use dots for sums. Under the null hypothesis that 𝑌 is independent of 𝑋 given 𝑍,
the maximised log-likelihood of the outcomes is ℓ0 = ∑𝑧 ∑𝑦 𝑛⋅𝑦𝑧 ln 𝑛⋅𝑦𝑧
𝑛⋅⋅𝑧
. Under the saturated
alternative it is ℓ1 = ∑𝑥,𝑦,𝑧 𝑛𝑥𝑦𝑧 ln 𝑛𝑥𝑦𝑧
𝑛𝑥⋅𝑧
. The nested likelihood-ratio statistic and the plug-in
conditional information are
𝐺
2 = 2(ℓ1 − ℓ0) = 2 ∑ 𝑛𝑥𝑦𝑧
𝑥,𝑦,𝑧
ln
𝑛𝑥𝑦𝑧 𝑛⋅⋅𝑧
𝑛𝑥⋅𝑧 𝑛⋅𝑦𝑧
, 𝐼̂
plug(𝑋; 𝑌 ∣ 𝑍) =
𝐺
2
2𝑛ln2
, (45)
the stratified form of (21). Two companion quantities are computed in the same pass. The plug-in
residual entropy of the outcome is 𝐻̂(𝑌 ∣ 𝑍) = −ℓ0/(𝑛ln2), the bits about 𝑌 that the conditioning
tuple leaves unexplained. And the observed-support degrees of freedom are df = ∑𝑧 ( 𝑟𝑧 − 1)(𝑐𝑧 −
1), where 𝑟𝑧 and 𝑐𝑧 are the numbers of occupied rows and columns in stratum 𝑧. The
implementation never allocates the Cartesian table (which has 2 ⋅ 3
𝑉
cells for 𝑉 lenses); it keys a
sparse map by the control tuple, and it also reports the number of strata, singleton strata,
occupied cells, expected cells below five and the smallest non-zero expected count.
The statistic is exact arithmetic and a treacherous estimate, because it fails in two opposite
directions as the conditioning set grows.
Inflation. While strata are populated but thin, each contributes its share of chi-square noise.
Under the null 𝔼[𝐺
2
] ≈ df, so the plug-in figure is biased upward by about df/(2𝑛ln2) bits. With
three-bin lenses the number of strata triples with each added control, and the bias crosses the
admission floor quickly.
Collapse. Once most strata hold a single observation, each such stratum has ℓ0 = ℓ1 = 0: one
observation is perfectly “explained” by its own stratum. The residual entropy 𝐻̂(𝑌 ∣ 𝑍) goes to
zero, and since 𝐼̂
plug(𝑋; 𝑌 ∣ 𝑍) ≤ 𝐻̂(𝑌 ∣ 𝑍) the conditional figure is forced to zero whatever the
truth. The conditioning tuple has memorised the outcome.
Experiment E3 shows both on one population (Figure 3). With 𝑛 = 4,000, a binary outcome and
three-bin controls that are each moderately informative, a candidate with true conditional
information of exactly zero shows 0.003 plug-in bits given two controls, 0.032 given four, 0.212
given six, then 0.123 given eight, 0.031 given ten and 0.007 given twelve, as the singleton share
Royse · Bits of Grounded Information · 10 November 2026
28
rises from 0 to 8%, 70%, 92% and 97% and the residual entropy falls from 0.94 to 0.01 bits. A
candidate that reads the outcome directly (0.167 bits standalone) shows 0.154 to 0.177 bits given
up to four controls, 0.305 given six, and then 0.147, 0.036 and 0.009. At six and eight controls the
null candidate clears the floor. From ten controls on, the informative candidate fails it. Beyond
four controls the two candidates receive the same verdict at every depth (measured).
Figure 3. Experiment E3. Plug-in conditional bits from the nested all-other statistic as the number of three-bin
conditioning lenses grows (𝑛 = 4,000, means over 30 draws). Left: a candidate whose true conditional
information is zero. Right: a candidate that reads the outcome directly. The dashed line is the null-bias prediction
df/(2𝑛ln2); the dotted line is the plug-in residual entropy of the outcome, which is an upper limit on the plug-in
conditional figure. The horizontal line is the 0.05-bit floor.
The structured-data programme met both regimes on real data. Across 4,747 nested statistics, full
twelve-view contexts were about 85% singletons; smaller complementary five-lens rosters cut the
singleton share to 42-45%, and 510 of 995 roster values then reached 0.05 plug-in bits against 39
of 995 in the full panel (measured, 14 October 2026). By the analysis above, neither count is
evidence of information: the full panel is in the collapse regime and the five-lens rosters are in the
inflation regime. For that reason the implementation hard-codes the honest reading. Each report
carries a diagnostic string (no residual target in the observed context; no conditional lens
variation; sparse support and dependence unproven; or support model and dependence
unproven), and the fields for effective sample size, p-value, confidence interval and admission are
fixed to null, null, null and false. The verdict of that date stands: zero lenses formally admitted,
with 100% development retrieval beside it. A debiased figure needs a valid null distribution on
the observed sparse support, an effective sample size for dependent pairs (Section 11.6), and a
multiplicity correction tied to a complete ledger of tests; an observed-minus-null-quantile
correction was tried in the six-class assay and is a bias-corrected test statistic, not a confidence
bound.
Royse · Bits of Grounded Information · 10 November 2026
29
9.7 An exact-context lower bound
There is one route to conditional bits that needs no model, no density estimate and no
asymptotics, at the price of being very conservative. It rests on three steps.
Step 1: witnesses. Fix, before looking at evaluation data, binary functions 𝑈 = 𝑓(𝑋) of the
candidate reading and 𝑉 = 𝑔(𝑌) of the outcome. By the conditional data-processing inequality
(Section 2.5), 𝐼(𝑋; 𝑌 ∣ 𝑍) ≥ 𝐼(𝑈; 𝑉 ∣ 𝑍).
Step 2: Pinsker. For a given context 𝑧 let 𝑎 = 𝑃(𝑈 = 1 ∣ 𝑧), 𝑏 = 𝑃(𝑉 = 1 ∣ 𝑧), 𝑐 = 𝑃(𝑈 = 1, 𝑉 = 1 ∣
𝑧) and 𝑑 = 𝑐 − 𝑎𝑏, the conditional covariance. The joint distribution of (𝑈, 𝑉) and the product of
its marginals differ by exactly |𝑑| in each of the four cells, so their total-variation distance is 2|𝑑|.
Pinsker’s inequality, 𝐷(𝑃‖𝑄) ≥ 2 TV(𝑃,𝑄)
2
in nats (Pinsker, 1964; Csiszár, 1967), gives
𝐼(𝑈; 𝑉 ∣ 𝑍 = 𝑧) ≥
8 𝑑
2
ln2
bits. (46)
Step 3: exact intervals. From 𝑛𝑧 evaluation units in context 𝑧, Clopper-Pearson intervals (32) for 𝑎,
𝑏 and 𝑐 give 𝑑 ∈ [𝑐lo − 𝑎hi𝑏hi, 𝑐hi − 𝑎lo𝑏lo], and the certified magnitude is 𝑑 = max{0, 𝑐lo −
𝑎hi𝑏hi, 𝑎lo𝑏lo − 𝑐hi}. A fourth interval bounds the context’s probability from below by 𝜋𝑧
. Summing
over a set 𝒵 of contexts chosen on a separate, outcome-blind design sample,
𝐼(𝑋; 𝑌 ∣ 𝑍) ≥ ∑𝜋𝑧
𝑧∈𝒵
8 𝑑𝑧
2
ln2
, (47)
with probability at least 1 − 𝛼 when each of the 4|𝒵| intervals is built at level 𝛼/(4|𝒵|), further
divided by the number of seeds and predeclared comparisons. A context contributes only if it has
at least 50 units and at least 50 on each side of the outcome witness. Contexts not selected
contribute zero to the bound, which is a statement about the bound and not about the information
in them.
The implementation is strict about what it does not prove. Contexts are compared by exact byte
equality of the complete native conditioning state, never by a digest or a summary; the design and
evaluation units must be disjoint; the evaluation extent is frozen in the plan, so there is no
optional stopping; and the returned record states that the result is conditional on independence of
units, which a unique identifier cannot establish, and that it does not authorise production
admission. It cleared one-bit and exclusive-or controls across five seeds and left zero-information
controls at zero (measured).
Its cost is sample size. In experiment E5, with four contexts and a true conditional information of
0.119 bits (covariance 0.10 in every context), the certified bound averages zero at 1,000 units,
0.022 bits at 10,000, 0.077 at 100,000 and 0.102 at one million; a true 0.029 bits is never certified
above the floor, and cannot be, since its Pinsker limit is 0.029 (measured; Figure 4). Pinsker’s
inequality is nearly tight for weak dependence (0.115 against 0.119 bits) and gives up more as
dependence grows (0.462 against 0.531). The bound is the right instrument when units are
plentiful and a guarantee is worth more than resolution, and the wrong one for a few hundred
anchors.
Royse · Bits of Grounded Information · 10 November 2026
30
Figure 4. Experiment E5. The exact-context lower bound (47) against the number of independent evaluation units,
for three strengths of conditional dependence (covariance 𝑑 in each of four contexts). Dashed lines are the true
conditional bits, dotted lines the Pinsker limit 8𝑑
2/ln2; the horizontal line is the 0.05-bit floor.
9.8 Directed and total quantities
Two further functionals of conditional information are implemented for diagnosis and are stated
here for completeness.
Transfer entropy (Schreiber, 2000) is the information a series 𝐴’s past carries about a series 𝐵’s
next value beyond 𝐵 ’s own past: 𝑇𝐴→𝐵 = 𝐼(𝐵𝑡+𝜏
; 𝐴past,𝐵past) − 𝐼(𝐵𝑡+𝜏
;𝐵past) , which is
𝐼(𝐵𝑡+𝜏
; 𝐴past ∣ 𝐵past) by (41). Both terms are estimated with (24); a direction is named only when
the two directed intervals separate, and the result is returned as provisional with a typed code
below 50 aligned samples.
Total correlation (Watanabe, 1960) is the redundancy among the readings themselves, with no
outcome involved:
TC(𝑅1, … , 𝑅𝑁) = ∑ℎ
𝑁
𝑖=1
(𝑅𝑖) − ℎ(𝑅1, … , 𝑅𝑁) ≥ 0, (48)
estimated with (23) and requiring at least 50 samples per slot. It gives one of two effective panel
sizes the systems report,
𝑁eff
TC = 𝑁 (1 −
TC
∑𝑖 ℎ (𝑅𝑖)
) clamped to [1, 𝑁], 𝑁eff
sr =
(tr 𝐶)
2
‖𝐶‖𝐹
2 =
(∑𝑗 𝜆𝑗)
2
∑ 𝜆𝑗
2
𝑗
, (49)
the second being the stable rank (Rudelson & Vershynin, 2007) of the matrix 𝐶 of pairwise
redundancies with unit diagonal, equivalently the participation ratio of its eigenvalues 𝜆𝑗
. It equals
𝑁 for an identity matrix and 1 for a matrix of ones. The 65 candidate football lenses of the
structured-data programme, 57 of them passing the pairwise screen, had an effective size of about
21 (measured). The first form divides by a sum of differential entropies and so depends on the
Royse · Bits of Grounded Information · 10 November 2026
31
units of the readings; it is meaningful only for readings on a common standardised scale, which is
how it is applied.
10 Redundancy: When Two Readings Are One
10.1 Scalarisation
Distinctness (the first condition of the contract) is a statement about 𝐼(𝜑𝑖
; 𝜑𝑗), the information
two instruments share about each other. That quantity cannot be estimated between two dense
readings at assay sample sizes, for the reasons of Section 6.5 applied twice. The systems therefore
measure redundancy on a scalar summary of each reading, and the choice of summary and
statistic is part of the definition of D1. Three forms are in use.
10.2 Histogram NMI of centroid readings
The reference form computes (22) between the two instruments’ centroid readings (18) over the
anchor sample; a pair’s redundancy is its maximum over anchors. This is the form under which
the fifteen legal lanes were seated, with a largest pairwise value of 0.322 (measured), and the
form of record in the identity assay, where the largest value between any two of fourteen
instruments was 0.154 (measured).
10.3 Debiased linear CKA
The engine’s ensemble assay measures redundancy between the full readings with linear centred
kernel alignment (Kornblith et al., 2019), the normalised Hilbert-Schmidt independence criterion
(Gretton et al., 2005) with linear kernels:
CKA(𝐴, 𝐵) =
HSIC(𝐴, 𝐵)
√HSIC(𝐴, 𝐴) HSIC(𝐵, 𝐵)
, HSIC(𝐴, 𝐵) =
1
(𝑛 − 1)
2
tr(𝐾𝐴𝐻𝐾𝐵𝐻), (50)
with 𝐾𝐴 = 𝐴𝐴
⊤, 𝐾𝐵 = 𝐵𝐵
⊤ and 𝐻 the centring matrix. The biased estimator above is inflated at
small 𝑛 and high dimension, so the implementation uses the unbiased fourth-order U-statistic for
each HSIC term (Song et al., 2012), computed over all four-subsets of rows when the sample is
small and over a seeded sample of distinct four-tuples otherwise, with a delete-group jackknife
over 32 blocks for the Monte Carlo standard error of the ratio. The value compared with the
ceiling is not the point estimate. It is min{1, max(0,raw) + 4 SE}: an upper estimate, so that
sampling noise in the redundancy statistic can only make a pair look more redundant. The plan’s
hash, seed and tuple count are stored with the card, and a card whose stored pair value differs
from the recomputed gate value is rejected at the trust boundary.
10.4 Rank correlation of pair readings, and monotone twins
The structured-data registry measures redundancy as the absolute Spearman correlation between
two lenses’ similarity readings on a fixed seeded set of pairs, with ceiling 0.6. Rank correlation is
invariant to monotone transformation of either reading, which gives an analytic pre-check: the
raw, logarithmic, min-max, z-scored and ranked versions of one stream are monotone images of
Royse · Bits of Grounded Information · 10 November 2026
32
each other, bin to identical alphabets, have rank correlation 1, and are one lens, not five. The check
costs nothing and removes a whole class of manufactured diversity before any estimate is run.
10.5 The ceiling is not the same ceiling under each statistic
The contract states one constant, 0.6. The three statistics give that constant three different
meanings, and the difference is large enough to change which instruments are seated.
Experiment E8 puts numbers on it. For two scalar readings with Gaussian dependence, a rank
correlation of 0.58 (linear correlation 0.6, sharing 0.32 bits) has a histogram NMI of 0.22 at 𝑛 =
192, 0.14 at 𝑛 = 1,440 and 0.09 at 𝑛 = 5,920. The NMI does not reach 0.6 until the correlation is
about 0.98 to 0.99, where the readings share 2.3 to 2.8 bits (measured; Figure 5). So a ceiling of
0.6 on rank correlation excludes moderate overlap, and a ceiling of 0.6 on histogram NMI excludes
only near-copies. The NMI also has the sample-size-dependent floor of Section 5.3, so its scale
shifts with 𝑛: independent readings score 0.156 at 𝑛 = 192 and 0.021 at 𝑛 = 5,920.
The production record shows the consequence. In the six-class assay of November 2026 the
redundancy rule was the rank correlation of pair readings. After the first instrument was seated,
four of the strongest remaining instruments had correlations with it of 0.709, 0.712, 0.724 and
0.758, exceeded the ceiling, and were removed before their conditional bits were measured. In the
identity assay on the same instruments under the NMI form, no pair exceeded 0.154 and nothing
was removed. Both runs obeyed the contract as written (measured).
I draw two conclusions and leave one question open. A redundancy figure must always be
reported with its statistic, summary, bin count and sample size, exactly as a bits figure is reported
with its estimator. And D1 in NMI form does little work beyond excluding duplicates, which is
acceptable only because D2 is conditional and does the real work of excluding redundancy; under
that reading D1 is a cheap pre-filter and should not be relied on for differentiation. The open
question is which meaning the contract intends. A rank correlation near 0.7 between two text
embedders’ pair similarities may reflect nothing more than the fact that both recognise topical
similarity, which every text embedder does; whether that shared structure should disqualify an
instrument is exactly what the conditional term is for. My present position is that the conditional
term should decide and the pairwise screen should be the permissive one, and that position is a
judgment, recorded here as such.
Royse · Bits of Grounded Information · 10 November 2026
33
Figure 5. Experiment E8. Histogram NMI against Spearman correlation for two scalar readings with Gaussian
dependence, at three sample sizes with the bin rule of Section 5.3. Dashed lines mark 0.6 on each axis. A value of
0.6 on the vertical axis is reached only near a correlation of 0.98.
11 Validity: When a Number Is Not a Measurement
An estimator always returns a number. The controls in this section decide whether the number is
to be believed, and each has fired in production. They share one design rule: a control is a
candidate with a known answer, run through exactly the same code path, at the same sample size,
against the same anchor, as the candidates whose answers are not known.
11.1 Monotonicity
By (8) the true joint information of a panel is at least that of its best member. An estimate that
violates this is wrong, and no further analysis is needed to know it.
The control fired in the legal deployment. With ten dense instruments at native dimension, 192
balanced samples and a three-class outcome (𝐻 = 1.585 bits), the best single instrument
measured 0.303 bits (interval [0.241,0.512]) and the joint panel 0.060 bits (measured). The
mechanism is the dimension bias of Section 6.5: ten concatenated readings place 192 points in a
space of the order of 104 dimensions. Experiment E2 reproduces it from first principles. Ten nearredundant instruments, each with 768 coordinates of which one carries a shared class signal, have
a true joint information of at least 0.611 bits. At 𝑛 = 192 the single-instrument estimates average
0.109 bits, the largest of the ten averages 0.202, and the joint estimate over all 7,680 coordinates
averages 0.051; the joint fell below the best member in 12 of 12 draws (measured; Figure 6).
Two responses are implemented, and they are different in kind. The union floor replaces the joint
estimate and its lower bound by the maximum over admitted members, records the raw joint
value beside it and sets a flag that the floor was applied. It restores a valid lower bound on the
joint information, because each member’s bound is one. It does not estimate the joint: it says the
panel carries at least what its best member does. The refusal declines to issue a sufficiency verdict
Royse · Bits of Grounded Information · 10 November 2026
34
from a joint estimate that violated monotonicity. The floor is right for ranking and reporting; the
refusal is right for a claim of sufficiency, where a floored value will almost always under-read and
a pass would be meaningless.
Per-instrument conditional comparisons and pairwise redundancy are not affected, since neither
uses the high-dimensional joint. What is unavailable at these sample sizes is the aggregate
statement “this panel carries 𝐵 bits about this outcome”.
Figure 6. Experiment E2. Ten near-redundant instruments at native dimension, 𝑛 = 192, three balanced classes.
The joint estimate (solid) falls as instruments are concatenated and ends below the largest single-instrument
estimate (dashed), although the true joint information is at least the true single-instrument value (dotted). Means
over 12 draws.
11.2 Known-zero controls
Proposition 5. If 𝑋 = 𝑓(𝑍) for a deterministic 𝑓, then 𝐼(𝑋; 𝑌 ∣ 𝑍) = 0 for every outcome 𝑌.
Proof. 𝐼(𝑋; 𝑌 ∣ 𝑍) = 𝐻(𝑋 ∣ 𝑍) − 𝐻(𝑋 ∣ 𝑍, 𝑌) and both terms are zero. ▫
Any function of the conditioning panel is therefore a candidate whose true marginal value is
exactly zero, on the real population, against the real anchor, with no assumption. The suites in use
take a panel member 𝑎 and a second member 𝑏 and form a copy 𝑎; a negation or reflection −𝑎; a
doubling 2𝑎; a rotation (𝑎 + 𝑏)/√2; a non-linear image sin(3𝑎); and, as a zero of a different kind,
independent noise. A valid admission estimator must return a lower bound below the floor for
every one of them.
The cases are not equally hard, and the difference is instructive. For a nearest-neighbour
estimator in the Chebyshev metric, a copy, a negation and a coordinate reflection leave the
pairwise distance matrix of the block unchanged, so the joint distance (a maximum over blocks) is
unchanged and the estimated gain is exactly zero. Doubling and rotation change the distance
matrix, although they are bijections and change no information. They test whether the estimator
has the invariance that Proposition 2 guarantees for the truth and that no finite-sample estimator
has for free.
Royse · Bits of Grounded Information · 10 November 2026
35
The suite ruled out an estimator. A proposal to centre the nearest-neighbour conditional estimate
by subtracting the median of a local-permutation surrogate (in the manner of the conditionalindependence test of Runge, 2018) was run on the real calibration and confirmation geometry of
the meaning-native programme, 1,008 and 600 rows, against five functions of the conditioning
block. The copy and reflection controls had exactly zero raw gain, as the argument above predicts,
and none of the ten raw estimates exceeded 0.05. After subtracting the surrogate median, more
than 0.05 bits appeared in 30 of 40 candidate-setting cells, up to 0.69 bits for the doubled copy
(measured, 25 October 2026). The recorded verdict is that surrogate centring is unusable on this
population. My explanation, which is consistent with Section 6.5 and which I have not tested
separately, is that permuting the candidate among neighbours breaks its functional tie to the
panel; the surrogate joint is then effectively higher-dimensional than the observed one, the
estimator’s downward bias is larger on the surrogate, and the difference of the two is positive for
a reason that has nothing to do with the outcome.
What the suite certifies is limited, and the stored reports say so. A failure proves the estimator
invalid on that population. A pass proves only that it does not manufacture bits for those
particular functions. Passing is necessary and not sufficient.
11.3 Planted-positive controls and the third verdict
A known-zero control guards against false admission. It says nothing about false rejection, and an
estimator that returns zero for everything passes every known-zero control. The complementary
control is a candidate with known positive information (Section 8.7), and the gate is usable only if
every known-zero lower bound is below the floor and every planted lower bound is at or above it.
Usability changes the meaning of a rejection, and the change has to be visible in the output. With
[𝐿,𝑈] the interval for a candidate’s conditional gain, the verdict is
verdict = {
ADMITTED gate usable and 𝐿 ≥ 𝛿,
NOT_ADMITTED gate usable and 𝑈 < 𝛿,
UNDERPOWERED otherwise.
(51)
The third state covers two situations: the interval straddles the floor, or the gate could not see its
own planted control. In both the assay has not measured the candidate, and the report must not
read as a judgment on it. I state this with some force because I got it wrong once. The six-class
assay of 3 November returned an empty admitted list on three anchors. On two of them the weak
planted control had lower bounds of −0.027 and −0.008, so the gate was unusable, and the empty
list was the estimator’s failure and not the instruments’. On the third the gate was usable and the
anchor (a chromosome label that description text cannot carry: at most 0.037 bits of 2.54 from
any of fourteen instruments) was the wrong question. I corrected the reading on 8 November:
underpowered on two anchors, a real negative about an unreadable anchor on the third, and no
evidence for or against any instrument as a sense (measured).
The same structure appears in the engine’s contract for fitted estimators, with a different
vocabulary: an estimate whose upper bound is below the floor is rejected as low signal; one
whose interval spans the floor is returned as unresolved; a redundancy interval entirely above the
ceiling is rejected as redundant and one that spans it is unresolved. Unresolved carries the
remediation “collect more grouped anchors and re-run”.
Royse · Bits of Grounded Information · 10 November 2026
36
11.4 Choosing an estimator before it sees the data
An estimator with tunable parts can be tuned until the preferred instruments pass. The defence is
to fix the estimator on data that cannot contain the answer. The stacked estimator of Section 8.4
was selected among five variants on synthetic instances only, by a rule written before the
benchmark was run, and the real assay refuses to start unless the selection file’s hash and the
estimator code’s hash match the pinned values. The identity assay’s docstring, with its estimator,
controls, verdict rule and thresholds, was committed before any reading existed. Predeclaration
does not make an estimator correct. It removes one way of being wrong that no control can detect
afterward.
11.5 Random-lens and label-permutation controls
Two cheaper controls run with every standalone assay. A random lens (independent Gaussian
vectors pushed through the same chunking, profile and estimator path) must read below the floor,
which checks the pipeline for leakage of the label through anything other than the reading. And
the strongest real lens, assayed against a random permutation of the labels, must read below the
floor, which checks the estimator’s null behaviour on the real geometry. Both must fail for the run
to be reported; a run in which a random lens carries bits is a run with a bug.
11.6 Effective sample size
Every interval in Section 7 assumes the resampled units are independent. Pairs that share an
entity, a history or a source are not, and treating them as independent shrinks every interval. For
equally correlated observations in clusters of mean size 𝑚‾ with intraclass correlation 𝜌𝑐
, the
effective sample size is 𝑛/(1 + (𝑚‾ − 1)𝜌𝑐) (Kish, 1965). The structured-data programme took the
constructive route: it counted the comparison pairs whose histories were fully disjoint, which
reduced 150,547 pairs to 4,074 (measured). The second number is the sample size any inferential
statement can use. A formal admission in that programme waits on a valid treatment of the
dependence, and that is one of the stated reasons no lens there is admitted in bits.
11.7 Multiplicity and the ledger
An assay over many lenses, anchors, rosters and seeds is a family of tests, and the best of many
lower bounds is biased upward. Two mechanisms address this. Selection and certification use
disjoint rows: instruments are ordered greedily on design rows and certified in that order on
evaluation rows, stopping at the first failure, so the winner’s curse of the selection step does not
contaminate the certified figure. And error budgets are divided over the predeclared family, as in
the Bonferroni allocation of Section 9.7. Neither is complete without the family being known,
which is why every test ever run is appended to a ledger and why the absence of a complete
execution ledger is listed as a blocker to admission in the structured-data programme. A threshold
tuned toward a gate is the degenerate case of the same problem, and the contract forbids it: the
floor, the ceiling, the sample floor and the five-sense minimum are constants.
Royse · Bits of Grounded Information · 10 November 2026
37
11.8 Arithmetic
Finally, the arithmetic itself is audited. Bits are computed in double precision and converted to the
stored single-precision type only after validation, with an explicit check that the reported interval
contains the reported point. A single-precision accumulation in a correlation path of the
structured-data programme drifted by 4.53 × 10−6 between two orders of summation; the
auditor caught it, the path was moved to explicit double precision with error below 10−14, and no
tolerance was loosened (measured). Non-finite values anywhere in an estimate are a typed error.
The effective-rank computation falls back to double precision when a trace or Frobenius norm is
not representable and refuses when the result is not. None of this is deep, and all of it is necessary,
because a gate at 0.05 is only as sharp as the last digit that reaches it.
12 From Bits to Decisions
12.1 Admission
The differentiation contract is a decision procedure on intervals. For a candidate lens with
conditional-gain interval [𝐿,𝑈] about a grounded anchor and largest redundancy interval [𝜌𝐿
, 𝜌𝑈]
against the seated panel, the engine’s rule is, in order:
1. If the lens is not a frozen learned encoder, refuse (a deterministic transform of an explicit field
is carried as an exact value and is not a sense).
2. If the estimate lacks five-seed reliability evidence, or its seed dispersion is at least its
magnitude, return unresolved.
3. If 𝑈 < 𝛿, reject as low signal. If 𝐿 < 𝛿 ≤ 𝑈, return unresolved.
4. If 𝜌𝐿 > 𝜌max, reject as redundant. If 𝜌𝐿 ≤ 𝜌max < 𝜌𝑈, return unresolved.
5. Otherwise admit, and record the point values that decided.
A meaning is then asserted for an atom only when at least five admitted lenses are present for that
atom. With fewer, the result is a named sensory gap, and it is served to no one.
One refinement addresses rare strata. Conditional on a stratum variable 𝑆, the information is a
frequency-weighted average over strata,
𝐼(𝑅; 𝑌 ∣ 𝑆) = ∑𝑝
𝑠
(𝑠) 𝐼(𝑅; 𝑌 ∣ 𝑆 = 𝑠),
so a lens that is the only carrier of the outcome in a stratum of frequency 2% contributes at most 2%
of that stratum’s bits to a global figure and fails any global floor. The contract’s stratified form
takes as the effective figure the larger of the global bits and the bits within any stratum where the
lens is the sole carrier, with no multiplication by the stratum’s frequency. The reasoning is that a
decision made inside that stratum needs the lens, however rarely the stratum occurs.
12.2 Sufficiency and the deficit
A panel may support a grounded claim about an outcome only if its information reaches the
outcome’s entropy. The gate is applied to the lower bound, and only for an estimate with a passing
power calibration:
Royse · Bits of Grounded Information · 10 November 2026
38
sufficient ⇔ 𝐿Φ ≥ 𝐻(𝑌), Δ = max(𝐻(𝑌) − 𝐿Φ, 0). (52)
There is no slack term. By Proposition 1 nothing computed from the panel can exceed 𝐼(Φ; 𝑌), so
the gate is evaluated before anything is trained.
When the gate fails the deficit is split across slots so that the report names where the shortfall lies.
With 𝑏𝑖
the marginal bits of slot 𝑖,
Δ𝑖 = Δ ⋅
𝑤𝑖
∑𝑗 𝑤𝑗
, 𝑤𝑖 =
1
𝑏𝑖 + 0.01 . (53)
The weights are inversely proportional to what each slot already contributes, so the weakest slot
is assigned the largest share; the constant keeps a slot with zero marginal bits from taking all of it.
This is an attribution rule and not a theorem (a deficit has no unique decomposition), and its
output is a routing instruction: propose a lens against the weakest slots, add outcome anchors
when no slot is attributable, or increase samples when the estimate is underpowered.
A certified aggregate without a joint estimate. Section 11.1 shows that a direct estimate of
𝐼(Φ; 𝑌) in the concatenated space fails at assay sample sizes. The chain rule supplies a substitute
that never enters that space.
Proposition 6 (chain-rule certificate). Let instruments be certified in an order fixed before the
evaluation data are seen, and let 𝐿𝑖 be a lower bound on 𝐼(𝑌;𝜑𝑖
∣ 𝜑1, … ,𝜑𝑖−1) that holds with
probability at least 1 − 𝛼𝑖
. Then
𝐼(𝑌;𝜑1, … ,𝜑𝐾) ≥ ∑𝐿𝑖
𝐾
𝑖=1
with probability at least 1 −∑𝛼𝑖
𝐾
𝑖=1
. (54)
Proof. The chain rule (7) writes the joint information as the sum of the conditional terms, and by
the union bound all 𝐾 lower bounds hold together with probability at least 1 − ∑𝑖 𝛼𝑖
. ▫
The certificate assembles a statement about the whole panel from comparisons that each add one
instrument, and it accounts for synergy with earlier instruments because each conditional term
includes it. In the identity assay the two certified lower bounds are 6.02 and 0.48 bits, so the panel
is certified at 6.50 bits; the direct held-out estimate for the same panel is 6.72 (measured). The
condition ∑𝑖 𝐿𝑖 ≥ 𝐻(𝑌) is then a sufficient condition for (52) that needs no joint estimate. Its
validity is exactly the validity of the individual conditional bounds, which is the subject of
Proposition 4 and Section 11, and it is conservative by the slack in each of them.
The deficit translates directly into what can and cannot be achieved, by (10). Take the legal
citation outcome: three balanced classes, 𝐻 = 1.585 bits, and after the union floor a panel figure of
0.303 bits (the point value of its best member), so Δ = 1.282 bits. Fano’s inequality requires
𝐻𝑏(𝑃𝑒) + 𝑃𝑒
log22 ≥ 1.282, which gives 𝑃𝑒 ≥ 0.349: no rule computed from that panel can be right
more than 65.1% of the time on an outcome where guessing is right 33.3% of the time. The
Hellman-Raviv bound gives 𝑃𝑒 ≤ 0.641 for the optimal rule. The refusal to sell judge-outcome
prediction is this pair of numbers. A sufficient panel, by the same two inequalities, has 𝑃𝑒 = 0.
Royse · Bits of Grounded Information · 10 November 2026
39
12.3 Bits per unit of resource
Every instrument costs accelerator memory, host memory and time per input, and a panel has a
budget for each. The engine prices a lens by its density on each axis, 𝑏𝑖/resource𝑖
, and by its
density on the dominant budget fraction 𝑓𝑖 = max{vram𝑖/𝑉, ram𝑖/𝑀, ms𝑖/𝑇}. Packing is greedy
in decreasing 𝑏𝑖/𝑓𝑖 among lenses that pass admission, followed by one comparison: if the single
best feasible lens carries more bits than the whole greedy selection, it replaces the selection. That
is the classical greedy rule for the knapsack problem with its guard against the one large item
(Dantzig, 1957).
In the legal deployment two token-preserving instruments were awarded at 0.223 and 0.191 bits
per gibibyte of pinned index, and a learned-sparse lexical lane that had been carried as free was
dropped when it projected to 3,195 MiB for 0.250 marginal bits, 0.078 bits per gibibyte and the
worst value on the panel (measured).
The rule’s limit is the one this paper keeps returning to: it sums standalone or marginal bits as if
they were additive, and by Section 9.1 they are not. Greedy selection has a guarantee when the
objective is submodular (Nemhauser et al., 1978), and the information of a set of readings about
an outcome is submodular when the readings are conditionally independent given the outcome
(Krause & Guestrin, 2005) but not in general, because synergy violates it. The packing is therefore
a heuristic whose output is re-assayed as a panel, and a lens dropped for density is dropped with
its loss recorded.
12.4 Guard thresholds
A guard accepts an output only if every required slot’s similarity to its reference is at least a perslot threshold 𝜏. The threshold is a decision on scores, calibrated so that its error rate is a chosen
number. From at least 50 known-bad scores the calibration takes the smallest 𝜏 for which the
empirical false-accept rate is at most the target and, in addition, an exact one-sided binomial test
rejects the hypothesis that the true false-accept rate is as large as the target:
𝜏 = min {𝑡:
𝐴(𝑡)
𝑛bad
≤ FAR∗
and Pr[Bin(𝑛bad, FAR∗
) ≤ 𝐴(𝑡)] ≤ 𝛼}, (55)
where 𝐴(𝑡) is the number of known-bad scores at or above 𝑡. The second condition is equivalent
to requiring the upper end of a one-sided Clopper-Pearson interval for the false-accept rate to be
at most the target (in the spirit of the distribution-free guarantees surveyed by Angelopoulos &
Bates, 2023). Default targets are 0.01 for identity slots, 0.03 for content slots and 0.05 for stylistic
slots. The achieved false-accept and false-reject rates and a hash of the calibration corpus are
stored in the profile. The threshold is capped by the oracle’s self-consistency (Section 3.4).
12.5 Bits against a price
When a market quotes a probability 𝑚𝑡
for a binary event and a model quotes 𝑞𝑡
, with outcomes
𝑦𝑡
, the model’s information advantage is the mean difference in log score,
Δ̂ =
1
𝑇
∑[𝑦𝑡
log2
𝑞𝑡
𝑚𝑡
+ (1 − 𝑦𝑡)log2
1 − 𝑞𝑡
1 − 𝑚𝑡
]
𝑇
𝑡=1
bits per event, (56)
Royse · Bits of Grounded Information · 10 November 2026
40
which by Section 2.7 is the model’s expected capital doubling rate when betting at the market’s
odds, and whose expectation is 𝔼𝐷(𝑝‖𝑚) − 𝔼𝐷(𝑝‖𝑞) for true conditional probabilities 𝑝: it is
positive only if the model’s probabilities are closer to the truth, in divergence, than the price is.
The logarithmic score is strictly proper (Good, 1952; Gneiting & Raftery, 2007), so neither
forecaster can improve its expected score by misreporting. The related absolute figure, 1 +
1
𝑇
∑𝑡
[ 𝑦𝑡
log2𝑞𝑡 + (1 − 𝑦𝑡)log2(1 − 𝑞𝑡)], is the bound (33) for a one-bit outcome.
The programme’s negative results are stated in this unit. A country-level geopolitical framework
scored −0.131 bits against the market price, a person-level framework −0.024 (interval
[−0.047, −0.005]) and a news framework −0.004, and the forecasts were withdrawn although
they were calibrated (measured). Calibration says that events given probability 𝑝 occur with
frequency 𝑝. It does not say the forecast knows anything the price does not, and (56) is the
quantity that does. In football, text and time-series embedders over table rows carried at most
0.03 bits about game outcomes against 0.10 for a conventional model, and no model beat the
closing price (Brier score 0.2152 against 0.2117; measured). A price is a panel that is very hard to
add a sense to.
12.6 What to measure next
The selection loop is a sequential decision. At each step the candidate with the largest lower
bound on its conditional gain is added, and the loop stops when the best lower bound is below the
floor. The quantity being maximised is the expected information of an experiment in the sense of
Lindley (1956), and its value for a downstream decision is what Howard (1966) calls the value of
information; both are bounded above by the remaining budget 𝐻(𝑌) − 𝐼(panel; 𝑌). Three stopping
conditions have distinct meanings and the systems report which one occurred: the budget is
exhausted (the panel is sufficient); the candidates are exhausted (a sensory gap: commission an
instrument on different associations); or the estimator’s resolution is exhausted (underpowered:
change the anchor or the sample, not the threshold).
12.7 From admitted bits to an asserted meaning
In the calculus a meaning is a relational object: the readings of one atom by several instruments
together with the bindings among them (Royse, 2026a). The arithmetic of this paper does not
construct that object. It decides when the system is entitled to assert one, and what the assertion
is worth. Four statements summarise the link.
What five admitted senses guarantee. Each admitted sense has a certified conditional gain of at
least 𝛿 about a grounded outcome, given the senses admitted before it. By Proposition 6 a
constellation with five admitted senses therefore carries at least 𝐿1 + 4𝛿 certified bits about that
outcome, and its five readings are certified not to be five copies of one. That is the content of the
five-sense rule in bits: the minimum is a floor on demonstrated, non-redundant, grounded
information, and each further sense adds at least 𝛿 to it.
Meaning is asserted per atom. A slot that is absent for an atom contributes nothing for that atom,
however many bits its lens carries elsewhere. The bits report therefore carries a coverage mask
per slot, and the figure attached to an atom sums the marginal bits of only those slots observed for
it. That sum is an accounting figure and not an information: by Section 9.1 a sum of leave-one-out
Royse · Bits of Grounded Information · 10 November 2026
41
values overstates the joint information under synergy and understates it under redundancy. Its
use is to order atoms by how well they are covered and to refuse those below the five-sense floor.
Signals are not bits. A panel of 𝑁 instruments yields up to 𝑁 + (
𝑁
2
) + 1 structured signals per atom,
counting each reading, each pairwise binding and one graph scalar. That is a count of coordinates.
The information those coordinates carry about any outcome is bounded by 𝐼(Φ; 𝑌) ≤ 𝐻(𝑌)
whatever their number, and the number of them that behave as independent coordinates tracks
the effective panel size. With 65 candidate lenses of effective size about 21, the nominal count is
65 + 2,080 = 2,145 signals per atom and the same formula at the effective size gives 21 + 210 =
231. The honest report of a panel is three numbers together: the nominal signal count, the
effective size (49), and the certified cumulative bits (54) about each anchor.
A meaning is relative to its anchors. Every bit in this paper is a bit about an outcome that was
assayed. A constellation admitted against citation status and document identity has demonstrated
information about those, and nothing has been demonstrated about an outcome no anchor
touches. An assertion of meaning is therefore indexed by the panel and by the anchor family, and
extending it to a new kind of question requires a new anchor and a new assay, not an argument.
12.8 The typed outcomes
Table 3 collects the outcomes the measurement chain can return, with the condition in bits that
produces each. A refusal is a value of the calculus on the same footing as an admission: it has a
condition, an evidence record and a remediation.
Table 3. Typed outcomes of the measurement chain.
Outcome Condition Remediation carried with it
Trusted estimate grounded anchor; all validity checks pass none
Provisional estimate anchor absent or not grounded ground the anchor
Insufficient samples 𝑛 < 50; class size at most 𝑘; no admissible
subsample size
collect anchors
Degenerate input zero 𝑘-th radius; constant column; non-finite
value; zero norm
repair the reading or the sample
Degenerate target binary anchor with 𝐻̂(𝑌) < 0.30 bits choose an informative outcome
Estimator
underpowered
planted signal recovered below half; fit not
converged; gate unusable
more samples, lower dimension, or another
estimator
Low signal 𝑈 < 𝛿 retire or re-anchor
Unresolved 𝐿 < 𝛿 ≤ 𝑈, or redundancy interval spans the
ceiling, or seed dispersion at least the estimate
collect grouped anchors and re-run
Redundant 𝜌𝐿
> 𝜌max
retire; inspect the pair
Admitted 𝐿 ≥ 𝛿, 𝜌𝑈
≤ 𝜌max
, reliable, learned and frozen seat the lens
Sensory gap fewer than five admitted lenses for the atom commission an instrument; serve nothing
Insufficient 𝐿Φ < 𝐻(𝑌); deficit Δ split by (53) propose a lens for the weakest slots
Sufficient 𝐿Φ ≥ 𝐻(𝑌) with passing calibration prediction may be served behind the guard
Royse · Bits of Grounded Information · 10 November 2026
42
13 Synthetic Validations with Known Ground Truth
The argument of Sections 5 to 11 depends on eight claims about how estimators behave. I tested
each on synthetic data whose generating distribution is known, with fixed seeds and CPU-only
code that accompanies this paper. The implementations are my own transcriptions of the
formulas above (the Ross estimator (25) with inclusive counts and the subsample plan (30); the
nested statistic (45); the exact-context bound (47)); they are not the production binaries, and
agreement between the two is a check on the formulas as written here. Table 4 lists the
experiments, and Figures 2 to 7 show six of them. All results are measured in the sense of Section
1.4.
Table 4. The synthetic experiments (measured; scripts and raw results accompany the paper).
Claim tested Design Known truth Result
E1 Nearest-neighbour
bits fall with nuisance
dimension
3 classes; one informative
coordinate plus 𝑑 − 1 noise; 𝑛
from 96 to 768; 12 draws
0.645 bits 𝑛 = 192: 0.655 at 𝑑 = 1, 0.601 at 𝑑 = 8,
0.455 at 𝑑 = 24, 0.151 at 𝑑 = 240
E2 A joint estimate can
fall below its best
member
10 near-redundant lenses of
768 coordinates; 𝑛 = 192; 12
draws
joint at least
0.611 bits
mean single 0.109; best single 0.202; joint
0.051; violation in 12 of 12
E3 The nested plug-in
inflates, then
collapses
𝑛 = 4,000; binary outcome; 0
to 12 three-bin controls; 30
draws
0 (null case) 0.003, 0.032, 0.212, 0.123, 0.031, 0.007 bits
at 2, 4, 6, 8, 10, 12 controls
E4 Held-out log-loss
tracks identity
information; Fano
under-reads
2,048 items; noisy queries;
one fitted weight on cosine
exact posterior exact / bound / Fano: 10.69 / 10.71 /
10.06; 8.49 / 8.48 / 5.47; 4.89 / 4.92 / 1.41;
1.37 / 1.35 / 0.09
E5 The exact-context
bound is valid and
sample-hungry
4 contexts; binary witnesses;
𝑛 from 103
to 106
; 20 draws
0.029, 0.119,
0.531 bits
for 0.119: 0.000, 0.022, 0.077, 0.102; never
above truth
E6 The root interval
covers; the percentile
form does not
𝑛 = 192; 250 samples; 199
subsamples each
0.645 bits coverage 92.4% against 67.2%; mean
widths 0.324 and 0.163 bits
E7 Plug-in null bias
follows (𝐵 −
1)
2/(2𝑛ln2);
digamma is accurate
independent discrete pairs;
400 draws per cell
0 bits 4 bins, 𝑛 = 192: 0.0345 against 0.0338; 14
bins, 𝑛 = 192: 0.741 against 0.635;
digamma error 3.3 × 10−8
E8 A ceiling of 0.6 means
different overlap
under different
statistics
bivariate Gaussian; 𝑛 = 192,
1,440, 5,920; 60 draws
correlation set NMI at correlation 0.6: 0.22, 0.14, 0.09;
NMI reaches 0.6 near correlation 0.98 to
0.99
Four points deserve a sentence beyond the table.
In E1 the estimator’s standard deviation across draws at 𝑛 = 192 is 0.064 bits in one dimension
and about 0.08 to 0.10 in 8 to 24 dimensions. A floor of 0.05 bits is thus below one standard
deviation of a single assay on a few-class anchor, which is why admission is decided on an interval
and why a single unreplicated figure near the floor is uninformative.
Royse · Bits of Grounded Information · 10 November 2026
43
In E3 the null-bias prediction df/(2𝑛ln2) tracks the simulated plug-in value closely up to four
controls (0.029 predicted, 0.032 observed) and under-predicts at six (0.136 against 0.212), where
most expected cell counts are below five and the chi-square approximation that underlies it has
failed. The departure is in the direction of more inflation, not less.
In E4 the held-out bound is sometimes marginally above the exact value (10.71 against 10.69).
The bound holds in expectation; the two figures are computed on different query sets and differ
by sampling error. The Fano figure is a valid but weak bound whenever accuracy is moderate,
because a ranking that places the right item second carries information that top-1 error discards.
In E6 the root interval’s coverage of 92.4% is slightly below its nominal 95%. The estimator has a
small positive bias at this sample size (its mean is 0.666 bits against a truth of 0.645), and
subsampling intervals centre on the estimator’s own expectation; coverage of that expectation
was 92.8%. The construction is approximately calibrated; the percentile form is not.
Figure 7. Experiment E4. Identity among 2,048 items from noisy queries. The held-out log-loss bound (36) with a
single fitted weight tracks the exact information across the range; the Fano figure (37) from top-1 error is valid
and falls well below it once accuracy is moderate.
14 The Measured Record in Bits
Table 5 gathers the bits figures from the production programmes, with the estimator and sample
behind each. All rows are measured and author-checked; none has been independently replicated.
The systems themselves are described in the companion paper (Royse, 2026a) and its sources
(Royse, 2026c, 2026d, 2026e, 2026f); the engine is public (Royse, 2026b).
Royse · Bits of Grounded Information · 10 November 2026
44
Table 5. Measured bits figures across the programmes (2026; author-checked).
Programme and
date Quantity Value Estimator and sample Outcome
Code oracle, June panel about test
pass/fail
0.096, 0.125, 0.461 bits by
three estimators, of about 1
nine form-only sensors;
oracle self-consistency 1.0
over 300 runs
insufficient; no
predictor trained
Code oracle, June largest leave-oneout drop
0.031 bits per-sensor decomposition no sensor loadbearing
Legal, July lane bits, 19
candidates
changes of −0.193 to
+0.086 per lane when
truncation was removed
Ross estimator, 𝑘 = 3;
1,440 opinions; 4 anchors
ranking corrected;
superseded result
kept
Legal, July pooled against
token-preserving
0.253 to 0.467; 0.291 to
0.496; 0.449 to 0.513
same lane and
segmentation
two lanes awarded
Legal, July award density 0.223 and 0.191 bits per GiB;
dropped lane 0.078
marginal bits over pinned
index
budget rule applied
Legal, July citation outcome best lens 0.303
[0.241,0.512]; joint 0.060;
𝐻 = 1.585
Ross estimator, balanced
𝑛 = 192, ten dense lenses
monotonicity
violated;
insufficient; no
prediction product
Legal, July precedential status not computed 12 minority-class rows,
below 50
insufficient samples
Legal, July identity capacity
ceiling
log2
109,133 = 16.74 bits Fano route; certified share
set by the held-out query
count
available wherever
an exact-recall gate
runs
Biomedical, June planted signal and
null control
planted recovered; null read
zero and failed sufficiency
mixed estimator with
resampled intervals
calibration passed
Football, October table rows about
game outcome
text and time-series
embedders at most 0.03;
conventional model 0.10
held-out log score no market-beating
forecast
Football, October effective panel size about 21 of 65 candidates stable rank of the
redundancy matrix
reported beside the
nominal count
Geopolitics,
October
advantage over
market price
−0.131; −0.024
[−0.047, −0.005]; −0.004
mean log-score difference forecasts withdrawn
Structured data, 14
October
nested all-other
statistics
4,747 computed; 510 of 995
five-lens values at least 0.05
against 39 of 995 full-panel
plug-in conditional bits; 3-
bin alphabet
statistic only; zero
lenses admitted
Structured data, 14
October
independent
comparison pairs
4,074 of 150,547 disjoint-history count inference deferred
Meaning-native, 25
October
surrogate-centred
conditional
estimator
more than 0.05 bits on 30 of
40 known-zero cells;
maximum 0.69
nearest-neighbour
estimator; 1,008 and 600
rows
estimator refused
Meaning-native, 3
November
six-class anchors,
14 instruments
first lens 1.706 and 1.103
(lower 1.628, 1.042); second
0.110 and 0.098 (lower
0.078, 0.068)
stacked held-out gain; 766
to 2,583 evaluation rows
underpowered on
two anchors; third
anchor unreadable
(at most 0.037 of
2.54)
Royse · Bits of Grounded Information · 10 November 2026
45
Programme and
date Quantity Value Estimator and sample Outcome
Meaning-native, 8
November
identity anchor,
𝐻 = 12.53 bits
gate usable; weak control
0.138 [0.116,0.162]; strong
2.073 [1.981,2.161]
identity bound; 2,960
design and 2,960
evaluation queries
gate passed
Meaning-native, 8
November
admitted
instruments
first 6.18 (lower 6.02);
second +0.54 (lower 0.48);
best third 0.036
same; redundancy by NMI,
largest 0.154
two admitted;
sensory gap
Meaning-native, 8
November
panel about
identity
6.72 bits by log-loss; 3.73 by
Fano; of 12.53
same far from the ceiling
Meaning-native, 9
November
leave-one-senseout on the learner
no lens raises the others’
held-out loss beyond seed
noise; region loss +0.0187
and +0.0155 nats for two
lenses against seed noise
0.0139
seven arms of 20,000
updates; 300 development
documents; document
bootstrap
no lens passes the
used test
Three regularities in the table are worth stating, because each is one of the theoretical points
above appearing in data.
The anchor set the result more often than the instruments did. The same fourteen
instruments yielded zero admissions against six-class labels and two against document identity.
The code panel’s 0.46 of one bit and the citation panel’s 0.30 of 1.585 are statements that those
corpora do not carry those outcomes. The chromosome label is a statement that text does not
carry that fact. In every case the informative move was to ask what the outcome’s entropy was
and whether the readings could reach it, before asking anything about the lenses.
Standalone bits and conditional bits disagree by an order of magnitude. In the identity assay
the fourteen instruments carry between 0.36 and 6.19 bits standalone. After the first is seated, the
best conditional gain is 0.54 bits; after the second, 0.036. One commissioned instrument carries
5.06 bits alone and adds 0.002 after two others. Fourteen standalone figures amount, as this
estimator sees them, to two perspectives. This is Section 9.1 as a measurement, and it is the
reason the contract’s floor is written on the conditional term. The estimator’s known restriction
(one weight per instrument, no interactions) means the true number of perspectives may be
higher; it does not make the standalone figures a count of anything.
Admitted in bits is not the same as used by a learner. The leave-one-sense-out comparison
blinds one instrument’s input to a predictor and asks whether the other instruments’ held-out loss
rises beyond the change produced by a different random seed. No instrument passed. Blinding
costs on a joint region loss were of the size of seed-to-seed noise, and only two exceeded the
single available noise estimate. An information figure says what is available about an outcome;
whether a particular learner of a particular capacity extracts it is a separate empirical question,
and Xu et al. (2020) is the right frame for it. I treat the null as a possible method limit before a
finding: the predictor was small, the noise estimate rests on one seed pair, and blinding from the
start of training tests whether a model needs a lens when trained without it, which is the
conservative variant.
Royse · Bits of Grounded Information · 10 November 2026
46
15 Limits and Open Problems
Every production figure in this paper is author-checked and none is independently replicated.
Beyond that standing limit, the following are specific to the arithmetic of bits.
• No general estimator of conditional information exists in the systems. Four are
implemented and each has a named restriction. The leave-one-out probe difference inherits
the model error of both fits. The stacked held-out gain is bounded by its model class and by
Proposition 4. The identity bound is log-linear in one scalar per instrument and blind to
interactions. The nested statistic has no valid finite-sample inference on sparse support. The
exact-context bound is guaranteed and needs sample sizes of 105 and above. Admission is
sound to the extent that the controls of Section 11 pass on the population at hand, and no
further.
• Aggregate panel bits about an outcome are unavailable at assay sample sizes. The joint
nearest-neighbour estimate fails the monotonicity control; the union floor restores a valid
bound and not an estimate. A sufficiency verdict in the positive therefore still requires an
estimator that can carry the dimension, and the available routes are the chain-rule certificate
of Proposition 6 (a bound, and as valid as its conditional terms), a discriminative projection
per instrument before the joint estimate, and held-out bounds on the panel as a whole.
• The continuous estimator’s interval under-covers by a factor near 0.45 in width (Section
7.4). It decides no admission; it should be replaced by the root construction.
• The redundancy ceiling has no single meaning across the three statistics in use (Section
10.5), and histogram NMI carries a sample-size-dependent floor. A contract constant that is to
be compared across programmes needs one statistic of record or a stated conversion.
• Balanced sampling changes the prior. Figures from the categorical assay are informations
under a uniform class prior. They rank instruments correctly and overstate the bits available
at natural base rates for a skewed outcome.
• Units must be independent. Every interval assumes it. Where pairs share entities or histories,
the effective sample size is a small fraction of the count (4,074 of 150,547 in one measured
case), and intervals computed on the count are too narrow by the square root of the ratio.
• Anchor validity is outside the arithmetic. A repeatable oracle that is wrong yields confident
bits about the wrong thing, and nothing in Sections 5 to 12 can detect it.
• The floor and the ceiling are conventions. Section 2.7 says what 0.05 bits and 0.6 mean;
nothing here derives them. What can be derived is whether an assay can resolve them: by
experiment E1 a single few-class assay at 𝑛 = 192 has a standard deviation above the floor, so
the floor is meaningful only through intervals, planted controls and replication.
• The five-sense floor is not met in the meaning-native programme. Two instruments are
admitted on identity and none passes the learner-side test. Whether the public catalogue of
text embedders holds five differentiated perspectives is open; the measured standalone-toconditional collapse is evidence that it holds few, subject to the estimator’s stated restriction,
and the test of record is a richer predeclared estimator that must keep the same known-zero
controls below the floor.
• The synthetic experiments are Gaussian toy problems. They establish that the estimator
behaviours claimed here occur and reproduce from the formulas. They do not establish
magnitudes for real embedding geometry, which is anisotropic and clustered.
Royse · Bits of Grounded Information · 10 November 2026
47
16 Conclusion
The calculus of association makes one commitment that the rest of it depends on: decisions are
taken on bits of information about grounded outcomes, and on nothing softer. This paper has set
out what that commitment costs.
It costs a definition in which the outcome is part of the quantity, so that an instrument has no bits
in general and has a measured number of bits about each anchor it is assayed against, bounded
above by that anchor’s entropy and by everything the atom itself carries. It costs a declared
representation, because the truth is indifferent to coordinates and no estimator is. It costs an
estimator matched to the type of the reading and the outcome, each with a derivation, a bias that
can be stated, and an interval built for the way that estimator fails. It costs treating the conditional
term as the object of admission, in the knowledge that it is the hardest quantity in the subject and
that every available estimator of it is restricted. And it costs a set of controls with known answers
that are run with every assay and are allowed to overrule it: a joint estimate below its best
member is refused, an estimator that finds bits in a copy is discarded, a gate that cannot see its
planted control returns underpowered, and a result that is a statistic and not an inference is
stored with its admission field fixed to false.
What the commitment buys is that the system’s outputs are of a small number of kinds, each
defined by a condition on an interval in bits, and that a refusal is one of them. A deficit of Δ bits is
an error floor and an error ceiling. A marginal figure per gibibyte is a budget decision. A negative
log-score difference against a price is a withdrawn forecast. Software can act on these because
each is a number with a unit, a bound and a provenance, and because the arithmetic that produced
it is written down and can be checked by someone else.
The record so far is consistent with the theory in its uncomfortable parts as much as its
comfortable ones. The outcomes the corpora could not carry were identified as such before
anything was trained. The anchor turned out to bound the number of senses, as the chain rule
says it must. Fourteen standalone figures reduced to two admitted senses. And the apparatus
caught its own errors four times in ways this paper could then explain from first principles. The
open problems are equally definite: an estimator of conditional information that sees interactions
and survives the known-zero suite, an aggregate estimate, beyond the chain-rule bound, that
survives monotonicity, valid inference for sparse categorical conditioning, and a single meaning
for redundancy. Each is a measurement someone can run.
Declarations
Competing interests. I founded CalyxCash.com, a hosted money- and events-intelligence service
built on Calyx, and I built and operated the systems whose figures are reported here. Calyx is
source-available under the Business Source License 1.1. Nothing in this paper is legal, medical or
financial advice.
Reproducibility. The synthetic experiments of Section 13, the figure script, the raw results and
the reference-verification log accompany this paper. The engine whose assay crate is described is
public (Royse, 2026b), as is the meaning-native model repository (Royse, 2026c). Production
Royse · Bits of Grounded Information · 10 November 2026
48
figures were read back by me from persisted artifacts retained with SHA-256 manifests, which can
be made available to reviewers.
Acknowledgements. Drafting assistance: Claude (Anthropic), under my direction, from my
source code, measurement records and prior papers as of 10 November 2026. The synthetic
experiments were written and run in the same session. I am responsible for the claims.
Appendix A. Notation
Table A1. Notation.
Symbol Meaning
𝑋, 𝑌 atom; grounded outcome (anchor)
𝜑, Φ, 𝜑−𝑖
frozen instrument; panel; panel without instrument 𝑖
𝑅 = 𝑟(𝜑(𝑋)) the reading an estimator sees, under representation 𝑟
𝐻, ℎ, 𝐻𝑏
entropy; differential entropy; binary entropy function
𝐼(⋅;⋅), 𝐼(⋅;⋅∣⋅) mutual information; conditional mutual information (bits)
𝐷(𝑝‖𝑞) Kullback-Leibler divergence
𝜓 digamma function
𝑛, 𝑚, 𝑘 sample size; subsample size; neighbour order (𝑘 = 3)
𝜀𝑖
, 𝑚𝑖
, 𝑀𝑖
, 𝑁𝑦
𝑘-th same-class radius; same-class and all-class neighbour counts; class size
[𝐿,𝑈] interval for an estimate in bits
𝛿, 𝜌max
admission floor 0.05 bits; redundancy ceiling 0.6
Δ, Δ𝑖
sufficiency deficit; its share attributed to slot 𝑖
𝑃𝑒
error probability of the best decision rule
𝐺
2
, df likelihood-ratio statistic; observed-support degrees of freedom
𝑁eff effective number of instruments
Appendix B. Constants of the Measurement Chain
The values below are those in the code at the revisions I read. They are constants of the contract
or fixed parameters of an estimator; none is tuned per run.
Table B1. Constants and fixed parameters.
Constant Value Where it acts
Admission floor 𝛿 0.05 bits, on the lower bound D2; Sections 11.3, 12.1
Redundancy ceiling 𝜌max
0.6 D1; Section 10
Minimum admitted senses per
atom
5 (a floor, with no upper limit) D4; Section 12.1
Royse · Bits of Grounded Information · 10 November 2026
49
Constant Value Where it acts
Minimum anchored samples 50 every estimator
Neighbour order 𝑘 3 Sections 6.1 to 6.3
Subsamples for the mixed
estimator
999, seeded Section 7.2
Subsample size range [max(⌈𝑛
2/3
⌉, 𝑘 + 2), ⌊𝑛/2⌋] Section 7.3
Class-support failure allowed 0.01; at most 8 redraws Section 7.3
Continuous-estimator subsample ⌊4𝑛/5⌋ Section 7.4
Categorical assay sample 192 target; at least 32 per class; at most 2,048 Section 3.3
Landmarks in a profile 24 Section 4.3
Histogram bins 10 (engine); clamp(round√𝑛, 4,32) (reference
port)
Section 5.3
Probe seeds; holdout 5 fixed seeds; 20% group holdout Sections 7.5, 8.3
Probe solver ridge 10−4
; step min(0.35, 0.95/𝐿); tolerance
10−3
; at most 2,048 iterations
Section 8.3
Minimum informative target
entropy
0.30 bits (binary anchor) Section 3.3
Minimum planted-signal recovery 0.50 of the planted bits Section 8.7
Ensemble panel size at least 3 lenses to compute; 10 for a gate verdict Section 9.3
Diversity gate effective size at least 0.6max(𝑁, 10); at least 2
association families; mean redundancy at most 0.6;
every content lens at least 𝛿
Section 9.8
CKA uncertainty 32-block jackknife; gate value raw + 4 SE Section 10.3
Total-correlation quorum 50 samples per slot; 500 subsamples Section 9.8
Transfer-entropy defaults lags 1, 2, 4, 8; 500 subsamples Section 9.8
Exact-context bound 128 design units; 50 minimum per context and per
outcome side; family 𝛼 = 0.05; 5 seeds
Section 9.7
Identity assay 2 folds by 5 fold seeds; 2,000 query resamples;
planted 𝑑 = 2 and 𝑑 = 0.5
Sections 8.5, 8.7
Guard calibration at least 50 known-bad scores; target false-accept
0.01, 0.03, 0.05 by slot kind
Section 12.4
Deficit attribution offset 0.01 bits Section 12.2
Appendix C. Procedures
C.1 Standalone bits of one lens about a categorical anchor.
1. Load the anchored population; refuse if fewer than 50 rows, if any class cannot supply its
share of the balanced sample, or if the sampled entropy is not positive.
2. Draw the deterministic class-balanced sample. Record population and sample entropies (11).
3. Read each sampled atom through the lens in segments; unit-normalise; build the MaxSim
landmark profile (16)-(17). Refuse a scalar lens or a zero-norm profile.
Royse · Bits of Grounded Information · 10 November 2026
50
4. Compute the Chebyshev distance matrix. Refuse if any point has 𝑘 or more exact same-class
duplicates.
5. Compute the raw estimate (25) in double precision.
6. Choose 𝑚 by (30). Draw 999 class-supported subsamples without replacement; compute the
roots (28); form the interval (29); take the hull with the raw point; floor at zero.
7. Compute the centroid reading (18) for use in redundancy.
8. Run the random-lens and label-permutation controls through steps 3 to 6; refuse the run if
either reads at or above the floor.
9. Tag the estimate trusted or provisional by the grounding predicate, and append the record to
the ledger.
C.2 Conditional admission on an identity anchor.
1. Enumerate items with at least two segments and distinct text; set 𝐻 = log2𝑁. Split each item
into query and key halves; split items into design and evaluation halves.
2. For each lens compute the 𝑁 × 𝑁 MaxSim matrix between queries and keys, standardise by
row, and compute its centroid readings.
3. Compute pairwise redundancy (22).
4. Build the known-zero candidates (copy, doubling, negation, rotation, sine, noise) and the
planted positives (39).
5. On evaluation queries, with the first three public lenses as the panel, estimate each control’s
conditional gain from (36) with cross-fitted weights and a query bootstrap. The gate is usable
if every known-zero lower bound is below 𝛿 and every planted lower bound is at least 𝛿.
6. On design queries, select greedily: among lenses within the redundancy ceiling of every panel
member, add the one with the largest lower bound; stop when it is below 𝛿.
7. On evaluation queries, certify in the design order with the verdict rule (51); stop at the first
lens that is not admitted.
8. Report the admitted panel’s bits by log-loss and by Fano (37), and the verdict: five senses,
sensory gap, or underpowered.
C.3 Nested all-other statistic.
1. Require 5 to 13 distinct lens families, each binned to {0,1,2} by cuts frozen on training data,
and a binary truth vector of the same length.
2. For each candidate lens, key a sparse map by the tuple of all other lenses’ bins; accumulate the
3 × 2 table per key.
3. Accumulate ℓ0, ℓ1, observed-support degrees of freedom, strata, singleton strata, occupied
cells, and expected cells below five.
4. Return 𝐺
2
, the plug-in conditional bits and the residual target bits (45) with the diagnostic
string, and with effective sample size, p-value, interval and admission left unset.
References
Achlioptas, D. (2003). Database-friendly random projections: Johnson-Lindenstrauss with binary coins. Journal of
Computer and System Sciences, 66(4), 671-687. https://doi.org/10.1016/S0022-0000(03)00025-4
Agresti, A. (2013). Categorical data analysis (3rd ed.). Wiley.
Royse · Bits of Grounded Information · 10 November 2026
51
Angelopoulos, A. N., & Bates, S. (2023). Conformal prediction: A gentle introduction. Foundations and Trends in
Machine Learning, 16(4), 494-591. https://doi.org/10.1561/2200000101
Barber, D., & Agakov, F. (2003). The IM algorithm: A variational approach to information maximization. Advances
in Neural Information Processing Systems, 16.
Clopper, C. J., & Pearson, E. S. (1934). The use of confidence or fiducial limits illustrated in the case of the binomial.
Biometrika, 26(4), 404-413. https://doi.org/10.1093/biomet/26.4.404
Cochran, W. G. (1954). Some methods for strengthening the common 𝜒
2
tests. Biometrics, 10(4), 417-451.
https://doi.org/10.2307/3001616
Cover, T. M., & Thomas, J. A. (2006). Elements of information theory (2nd ed.). Wiley.
https://doi.org/10.1002/047174882X
Csiszár, I. (1967). Information-type measures of difference of probability distributions and indirect observations.
Studia Scientiarum Mathematicarum Hungarica, 2, 299-318.
Dantzig, G. B. (1957). Discrete-variable extremum problems. Operations Research, 5(2), 266-288.
https://doi.org/10.1287/opre.5.2.266
Dunn, O. J. (1961). Multiple comparisons among means. Journal of the American Statistical Association, 56(293),
52-64. https://doi.org/10.1080/01621459.1961.10482090
Efron, B. (1979). Bootstrap methods: Another look at the jackknife. The Annals of Statistics, 7(1), 1-26.
https://doi.org/10.1214/aos/1176344552
Fano, R. M. (1961). Transmission of information: A statistical theory of communications. MIT Press.
Feder, M., & Merhav, N. (1994). Relations between entropy and error probability. IEEE Transactions on
Information Theory, 40(1), 259-266. https://doi.org/10.1109/18.272494
Gao, S., Ver Steeg, G., & Galstyan, A. (2015). Efficient estimation of mutual information for strongly dependent
variables. Proceedings of the 18th International Conference on Artificial Intelligence and Statistics (AISTATS),
PMLR 38, 277-286.
Gao, W., Kannan, S., Oh, S., & Viswanath, P. (2017). Estimating mutual information for discrete-continuous
mixtures. Advances in Neural Information Processing Systems, 30.
Gneiting, T., & Raftery, A. E. (2007). Strictly proper scoring rules, prediction, and estimation. Journal of the
American Statistical Association, 102(477), 359-378. https://doi.org/10.1198/016214506000001437
Good, I. J. (1952). Rational decisions. Journal of the Royal Statistical Society: Series B, 14(1), 107-114.
https://doi.org/10.1111/j.2517-6161.1952.tb00104.x
Gretton, A., Bousquet, O., Smola, A., & Schölkopf, B. (2005). Measuring statistical dependence with Hilbert-Schmidt
norms. In Algorithmic Learning Theory (ALT 2005), Lecture Notes in Computer Science, 3734, 63-77.
Springer. https://doi.org/10.1007/11564089_7
Hellman, M. E., & Raviv, J. (1970). Probability of error, equivocation, and the Chernoff bound. IEEE Transactions on
Information Theory, 16(4), 368-372. https://doi.org/10.1109/TIT.1970.1054466
Howard, R. A. (1966). Information value theory. IEEE Transactions on Systems Science and Cybernetics, 2(1), 22-26.
https://doi.org/10.1109/TSSC.1966.300074
Johnson, W. B., & Lindenstrauss, J. (1984). Extensions of Lipschitz mappings into a Hilbert space. Contemporary
Mathematics, 26, 189-206. https://doi.org/10.1090/conm/026/737400
Kelly, J. L. (1956). A new interpretation of information rate. Bell System Technical Journal, 35(4), 917-926.
https://doi.org/10.1002/j.1538-7305.1956.tb03809.x
Khattab, O., & Zaharia, M. (2020). ColBERT: Efficient and effective passage search via contextualized late
interaction over BERT. Proceedings of the 43rd International ACM SIGIR Conference on Research and
Development in Information Retrieval, 39-48. https://doi.org/10.1145/3397271.3401075
Kish, L. (1965). Survey sampling. Wiley.
Royse · Bits of Grounded Information · 10 November 2026
52
Kornblith, S., Norouzi, M., Lee, H., & Hinton, G. (2019). Similarity of neural network representations revisited.
Proceedings of the 36th International Conference on Machine Learning (ICML), PMLR 97, 3519-3529.
Kozachenko, L. F., & Leonenko, N. N. (1987). Sample estimate of the entropy of a random vector. Problems of
Information Transmission, 23(2), 95-101.
Kraskov, A., Stögbauer, H., & Grassberger, P. (2004). Estimating mutual information. Physical Review E, 69(6),
066138. https://doi.org/10.1103/PhysRevE.69.066138
Krause, A., & Guestrin, C. (2005). Near-optimal nonmyopic value of information in graphical models. Proceedings
of the 21st Conference on Uncertainty in Artificial Intelligence (UAI).
Kullback, S., & Leibler, R. A. (1951). On information and sufficiency. The Annals of Mathematical Statistics, 22(1),
79-86. https://doi.org/10.1214/aoms/1177729694
Lindley, D. V. (1956). On a measure of the information provided by an experiment. The Annals of Mathematical
Statistics, 27(4), 986-1005. https://doi.org/10.1214/aoms/1177728069
McAllester, D., & Stratos, K. (2020). Formal limitations on the measurement of mutual information. Proceedings of
the 23rd International Conference on Artificial Intelligence and Statistics (AISTATS), PMLR 108, 875-884.
McGill, W. J. (1954). Multivariate information transmission. Psychometrika, 19(2), 97-116.
https://doi.org/10.1007/BF02289159
Miller, G. A. (1955). Note on the bias of information estimates. In H. Quastler (Ed.), Information theory in
psychology: Problems and methods (pp. 95-100). Free Press.
Nemhauser, G. L., Wolsey, L. A., & Fisher, M. L. (1978). An analysis of approximations for maximizing submodular
set functions I. Mathematical Programming, 14(1), 265-294. https://doi.org/10.1007/BF01588971
Paninski, L. (2003). Estimation of entropy and mutual information. Neural Computation, 15(6), 1191-1253.
https://doi.org/10.1162/089976603321780272
Pinsker, M. S. (1964). Information and information stability of random variables and processes. Holden-Day.
Politis, D. N., & Romano, J. P. (1994). Large sample confidence regions based on subsamples under minimal
assumptions. The Annals of Statistics, 22(4), 2031-2050. https://doi.org/10.1214/aos/1176325770
Politis, D. N., Romano, J. P., & Wolf, M. (1999). Subsampling. Springer. https://doi.org/10.1007/978-1-4612-1554-
7
Poole, B., Ozair, S., van den Oord, A., Alemi, A. A., & Tucker, G. (2019). On variational bounds of mutual information.
Proceedings of the 36th International Conference on Machine Learning (ICML), PMLR 97, 5171-5180.
Ross, B. C. (2014). Mutual information between discrete and continuous data sets. PLoS ONE, 9(2), e87357.
https://doi.org/10.1371/journal.pone.0087357
Royse, C. (2026a, October 30). The calculus of association: A formula for artificial general intelligence (3rd ed.).
Royse, C. (2026b). Calyx: An association-native database. https://github.com/ChrisRoyse/Calyx
Royse, C. (2026c). JIK: A from-scratch meaning-native language model that predicts the next meaning, not the next
token. https://github.com/ChrisRoyse/JIK
Royse, C. (2026d, October 14). When the tables learned to speak: How the calculus of association gave structured
data its own sense of meaning (White paper). https://calyxcash.com
Royse, C. (2026e, September). The database that cannot lie: Calyx, Leapable Law, and the birth of association-native
search (White paper).
Royse, C. (2026f, June 4). The oracle and the kernel: A falsifiable, substrate-bounded theory of domain superintelligence (Working paper).
Rudelson, M., & Vershynin, R. (2007). Sampling from large matrices: An approach through geometric functional
analysis. Journal of the ACM, 54(4), Article 21. https://doi.org/10.1145/1255443.1255449
Royse · Bits of Grounded Information · 10 November 2026
53
Runge, J. (2018). Conditional independence testing based on a nearest-neighbor estimator of conditional mutual
information. Proceedings of the 21st International Conference on Artificial Intelligence and Statistics
(AISTATS), PMLR 84, 938-947.
Schreiber, T. (2000). Measuring information transfer. Physical Review Letters, 85(2), 461-464.
https://doi.org/10.1103/PhysRevLett.85.461
Shannon, C. E. (1948). A mathematical theory of communication. Bell System Technical Journal, 27(3), 379-423.
https://doi.org/10.1002/j.1538-7305.1948.tb01338.x
Song, L., Smola, A., Gretton, A., Bedo, J., & Borgwardt, K. (2012). Feature selection via dependence maximization.
Journal of Machine Learning Research, 13, 1393-1434.
Student. (1908). The probable error of a mean. Biometrika, 6(1), 1-25. https://doi.org/10.2307/2331554
van den Oord, A., Li, Y., & Vinyals, O. (2018). Representation learning with contrastive predictive coding. arXiv.
https://arxiv.org/abs/1807.03748
Watanabe, S. (1960). Information theoretical analysis of multivariate correlation. IBM Journal of Research and
Development, 4(1), 66-82. https://doi.org/10.1147/rd.41.0066
Wilks, S. S. (1938). The large-sample distribution of the likelihood ratio for testing composite hypotheses. The
Annals of Mathematical Statistics, 9(1), 60-62. https://doi.org/10.1214/aoms/1177732360
Williams, P. L., & Beer, R. D. (2010). Nonnegative decomposition of multivariate information. arXiv.
https://arxiv.org/abs/1004.2515
Xu, Y., Zhao, S., Song, J., Stewart, R., & Ermon, S. (2020). A theory of usable information under computational
constraints. International Conference on Learning Representations (ICLR). https://arxiv.org/abs/2002.10689