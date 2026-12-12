The Calculus of Association:
A Formula for Artificial General Intelligence
Frozen Embedders as Manufacturable Senses, Constellations as Meaning, Grounded Kernels,
the Differentiation Contract, and the Meaning-Native Model
Third Edition, Revised and Extended Against Six Production Systems
Chris Royse
CalyxCash.com · chrisroyseai@gmail.com · YouTube: @LeapableAI · linkedin.com/in/christopher-royse-b624b596
30 October 2026 · third edition (first edition 3 June 2026; second edition 24 July 2026)
Abstract
This paper advances one claim: intelligence is the measurement and composition of associations, and meaning is
derived from associations among grounded instruments. A dictionary cannot define a word with a word; every
entry sends you to others (Harnad’s symbol grounding problem), yet the dictionary works, because meaning is
carried by the associations between words rather than by the words: model a dictionary as a graph and about
99% of it is definable from a grounding kernel of about 1%. Human intelligence runs this calculus on a biological
substrate through five senses; artificial general intelligence is the same calculus written down, with senses that can
be manufactured. The instrument is a frozen embedder: trained on a corpus’s associations and then frozen, it stops
being a vectoriser and becomes a measuring device whose output is an input’s coordinate in that corpus’s web of
associations. One such coordinate is an index, not a meaning. Meaning appears when the same atom is read by
several instruments whose training associations differ; the meaning of any one reading is the position of all the others,
and the differentiation contract (at least 0.05 bits beyond the panel about a real outcome, at most 0.6 correlation
with any admitted instrument, frozen weights, and at least five admitted senses before a meaning is asserted, a floor
rather than a ceiling) is the exact condition under which a second instrument is a second perspective rather than a
copy. Association alone is circular; a small grounded anchor set supplies the bottom, the data-processing inequality
bounds everything a panel can know, and a system built this way can measure its own ceiling and refuse at it instead
of guessing.
The first edition formalised this as four operations (measure, count, differentiate, compose) and three constructs
(Derived Data Abundance, meaning compression, Teleological Constellation Training) over three systems at 𝑁 = 7,
13 and 21 instruments. This edition reports what happened when the calculus was built as infrastructure and run,
between June and October 2026, over six further systems with measured results: Calyx, an association-native database
(about 570,000 lines of Rust) whose native record is the constellation and whose laws are no-flatten, fail-closed and
grounding-mandatory; Leapable Law, 109,133 Ohio opinions carved from a full scan of 10,798,347 American opinions,
measured through a fifteen-lane panel admitted in bits, with a recall-gated kernel (1,298 members, recall 1.0 over 63
held-out queries against a 0.95 gate) and a public console that is architecturally unable to fabricate a citation (two
planted fabrications and one real case cited for a false proposition, all three caught); a biomedical engine that mined
198,993 clinical records into 726 falsification-screened hypotheses, rediscovered an approved therapy at the top of its
own ranking, and now blocks the target-match fallacy by source-backed mechanistic direction; CalyxCash.com,
where the calculus was extended to structured data by commissioning small contrastive instruments on the data’s
own associations (same-team-same-season retrieval 88.9% against 0.6% for a text embedder over the same rows;
100% precision@10 in development on identity, scope, behavioural and relational questions across money-fund,
crypto, prediction-market, campaign-finance, lobbying, labour and bond-market sources, in three seeds and on
held-out actors; a first sealed test at 98.47%, kept as a failure); and the meaning-native language model (MNLM,
“JIK”; github.com/ChrisRoyse/JIK), trained from scratch over constellations rather than tokens, which on its first run
beat a copy baseline on twelve of twelve senses and, asked to render meanings it could not ground, accepted 0.0% of
its own output rather than emit it. The calculus also returned clean negatives where the data could not carry the
claim (0.060 bits against a 1.585-bit judicial outcome; 0.46 of the bit a code oracle requires; forty-two temporal lenses
admitted zero; a geopolitical framework that lost 0.131 bits to the market price and was withdrawn), and the paper
treats those refusals as the formula working. Every number is tagged measured (read back from persisted bytes,
author-checked) or projected. The formal core is restated with what the systems taught: the five-sense rule, the
1
Royse · The Calculus of Association Third edition · 30 October 2026
medium principle (why unstructured data is easy and structured data is hard), the kernel as compression, index
and answer path, the monotonicity and known-zero controls that bound what the estimator can measure, and the
behaviour of a predictor that regresses the mean of a multimodal next meaning. The claim stays bounded by the
associations present in the chosen corpora and by the anchors they touch.
Keywords. artificial general intelligence; calculus of association; grounded association; symbol grounding; frozen
embedders as instruments; constellations; differentiation contract; mutual information; data-processing inequality;
grounding kernel; association-native database; fail-closed refusal; meaning-native language model; structured-data
senses; full-state verification.
1 Introduction
1.1 A dictionary that should not work
Open a dictionary and try to find where meaning is stored.
You cannot define a word with a word: every definition is
built of other words, whose definitions are built of others,
and the trip is a merry-go-round of symbols that never comes
to rest on what anything means. Harnad (1990) named this
the symbol grounding problem and made it vivid with the
Chinese/Chinese dictionary-go-round: with only a monolingual dictionary in a language you do not speak, you pass
endlessly from one meaningless string to another. The words,
in themselves, are empty.
And yet a dictionary works. What carries the meaning
is not the words but the associations between them: which
word is invoked to define which. Vincent-Lamarre et al. (2016)
made this quantitative. Model a dictionary as a directed graph
of definitional links and roughly 99% of it can be defined, by
association alone, from a grounding kernel of about 1% (a
minimum feedback vertex set) that must be anchored outside language. The mental lexicon has the same shape: a
small-world, scale-free association graph that grows by differentiation (Steyvers & Tenenbaum, 2005).
That is the thesis of this paper, stated at full strength. Intelligence is the measurement and composition of associations;
everything else (search, planning, generation) is downstream
of it. Meaning is derived from associations among grounded
instruments. Human intelligence is this calculus run on a
biological substrate, fed by five senses that evolution fixed.
Artificial general intelligence is the same calculus written
down, fed by senses that can be manufactured, admitted and
retired by measurement, and added without limit. The word
general is not a boast but a consequence. Because instruments
can be commissioned for any axis of association a corpus
exists for, and because the cross-terms bridge any pair of domains, the same machine spans video, code, case law, clinical
knowledge, money flows and football without a new model
per task.
A single representation, like a single word, means nothing
in isolation; meaning is the structured relation between representations, anchored at a small set of grounded points. It
follows that a system which can systematically measure associations (project an object through many lenses), count them
(the combinatorial cross-terms and the association graph),
differentiate them (keep only those that carry new grounded
information) and compose them (name regions, derive the
kernel, gate against it) is running the engine of intelligence
itself.
The first edition of this paper (June 2026) built that engine,
formalised it, and measured it where it ran: three systems
at seven, thirteen and twenty-one instruments, a voice reproduced at 0.961 encoder-matched speaker similarity, and
a style model that holds character under prompt injection.
The second edition (July 2026) added the conditions under
which the framework’s own measuring apparatus fails. This
edition is different in kind. Between June and October 2026
the calculus was built as infrastructure and run over six further systems. Each did something the standard architecture
cannot, and each also refused where the standard architecture
would have guessed. The paper is therefore no longer only
a formula. It is the formula, the machine, and the record of
the machine against reality, including the record of what it
declined to say.
1.2 Three failures, one cause
Three failures of current systems are, on this account, one
failure seen from three sides.
The data wall. Frontier pre-training has nearly reached
the ceiling of high-quality public text. Villalobos et al. (2024)
put the stock of public human text at roughly 300 trillion
tokens and project that it will be fully used between 2026
and 2032. Longpre et al. (2024) found that in a single year
(2023–2024) restrictions rendered about 5% of all tokens in
the C4 corpus, and more than 28% of its most actively maintained critical sources, fully unavailable for training. The
most-discussed response, training on generator-synthesised
data, is bounded: Shumailov et al. (2024) show in Nature that
recursive self-generation drives an irreversible distributional
drift they call model collapse. Both standing responses (buy
more real data; make more synthetic data) count Shannoncompressed tokens, and both stay inside the collapse-prone
recursion the moment they generate. The wall is what you
hit when you count tokens instead of the associations among
them.
Fabrication. On 22 June 2023 a federal judge in New York
fined two lawyers and their firm $5,000 because they had “sub2
Royse · The Calculus of Association Third edition · 30 October 2026
mitted non-existent judicial opinions with fake quotes and
citations created by the artificial intelligence tool ChatGPT”
(Mata v. Avianca, Inc. 2023). The case became famous, and it
did not stay unique: the same failure has recurred in courtrooms since, through every vendor and every “hallucinationreduction” release, because it is a property of the architecture,
not a bug in a model (Royse, 2026i). Kalai et al. (2025) prove
why. Hallucination in a generative model is ordinary misclassification in an “Is-It-Valid” problem whenever the training
signal cannot distinguish valid from invalid statements, and
it persists because evaluation rewards guessing. Retrievalaugmented generation bolts a nearest-neighbour lookup to
the front of a plausibility machine and hopes the retrieved
passages keep the generator honest. The generator remains
free to blend, misattribute and interpolate, and the retrieval
layer has no notion of proof, sufficiency or refusal.
The dark half of the data estate. Text, images and
audio learned to carry meaning years ago, because frozen
embedders exist for them. The tables that hold most of what
institutions know (filings, ledgers, registries, sensor logs, clinical records) stayed dark. You could query a table by exact
conditions or train a model to predict one label from it, but
you could not ask it “show me the records that are like this one,
and tell me why.” Serialising a row as a sentence and sending
it through a text embedder does not help. Measured on the
question “find other games by this same team in this same
season,” chance was 0.5%, standardised table columns scored
0.8% and a strong text embedder over the row-as-sentence
scored 0.6% (Royse, 2026l).
Each of these is a consequence of a storage and learning
layer with no concept of measurement, no concept of grounding, and no concept of refusal. A vector database stores one
opaque point per document and answers every question with
“here are the nearest points.” A token model learns to continue
symbols and has no built-in way to say “I do not know.” A
table has no instrument that reads it as a table. The calculus
of association replaces the proximity question with four verbs
executed natively by the store, admits instruments only in
bits about real outcomes, and treats “the corpus does not contain enough to answer this” as a correct and valuable answer.
The three failures then become three measurements: the association count instead of the token count; the sufficiency
gate instead of the guess; a commissioned instrument trained
on the table’s own associations instead of a text embedder
pointed at a description of it.
1.3 The reframe: a frozen embedder is a sense, and
senses are manufacturable
Training an embedder on a corpus and then freezing its
weights does not store the corpus. It stores the geometry of
how everything in that corpus related to everything else. Levy
and Goldberg (2014) showed that skip-gram with negative
sampling implicitly factorises the matrix of shifted pointwise
mutual information (PMI) between words and contexts. Huh
et al. (2024) extended the observation across architectures,
objectives and modalities, arguing that the converged representation kernel approaches the PMI over the latent events
that generate observations. Across these results the content of
an embedding is the same thing: a low-dimensional summary
of which other things this thing is associated with, and how
strongly, in the corpus it was trained on.
Freeze the weights and the function becomes deterministic
(the same bytes give the same vector, byte for byte, which is
checkable), auditable (its identity is a content address over
name, weight hash, training-corpus hash and output shape)
and total on its medium (it returns a coordinate for every
input of that kind, whether or not the input resembles anything in the corpus). That combination is what a measuring
instrument is. So when a new input 𝑥 is projected through
a frozen 𝜑, the output 𝜑(𝑥) is not an encoding of 𝑥. It is a
measurement of 𝑥 against the whole web of associations 𝜑
compressed: 𝑥’s coordinate inside it. Three moves stack on
this observation and organise the paper.
1. One frozen embedder is one designable sense. The
corpus you train on is the perspective you get, so the instrument is manufacturable. A legal-register instrument
is a model frozen on legal text; a code-structure instrument is one frozen on source code; a “same entity across
measurements” instrument for a financial table is a small
contrastive encoder frozen on that table’s own rows. You
commission a perspective for any axis of association you
can assemble a corpus for, and you admit or retire it by
its measured bits. A machine’s number of senses is not
limited.
2. 𝑁 senses are 𝑁 association-spaces, and the (︁𝑁
2
)︁
crossterms are associations between associations. The
pairwise term does not measure the object twice. It measures how the object’s position in lens 𝐴 relates to its position in lens 𝐵, which is a fact about the object that neither
corpus contains. That is the structured-analogy operator,
and it can relate two things that share no surface features,
because the relation lives in latent, transitive association.
The marginal positions are the signs; the cross-terms are
the signified.
3. A centroid plus a threshold is a label; a centroid set
plus its cross-terms is a definition; a recall-gated
kernel is a memory. Name a region of an associationspace and gate membership with a per-slot threshold, and
continuous geometry becomes a discrete, countable, auditable label. Add the cross-terms and the label hardens
into a definition: the position in any one lens is only an index, and the meaning is the constellation of positions the
other lenses report at that index. Weave the associations
between records into a graph, derive the minimal set of
records from which the rest follows, and gate that set on
held-out recall. That set is the corpus’s kernel, and it is
simultaneously a compression, an index and an answer
path.
Figure 1 draws the whole machine on one line. Section 2 de3
Royse · The Calculus of Association Third edition · 30 October 2026
Atom
sentence,
clause,
function,
frame, row
𝜑1
𝜑2
𝜑3
.
.
.
𝜑𝑁
frozen senses, 𝑁 ≥ 5
Constellation
typed slots:
Dense, Sparse,
Multi, Absent;
never flattened
Weave
(︁𝑁
2
)︁
cross-terms
within; association
graph between
Differentiate
admit a sense
only for ≥0.05 bits
beyond the panel,
≤0.6 redundancy
Compose
recall-gated kernel;
per-slot guard 𝐺𝜏
Answer
provenance
path
Refuse
typed deficit
named
Grounded anchors: tests run,
cells reported, events coded, speakers recorded, outcomes observed
measure
count
differentiate
compose
Figure 1. The calculus of association as built. An atom is measured by 𝑁 ≥ 5 frozen, hash-pinned instruments (senses). Their typed readings
form a constellation that is never flattened. The weave counts associations within an atom (the (︁𝑁
2
)︁
cross-terms) and between atoms (the
association graph); differentiation admits only instruments that add measured bits about a grounded outcome; composition derives the
recall-gated kernel and the per-slot guard. Every output is either an answer carried by a provenance path or a typed refusal with its deficit
named. Five senses is the minimum before a meaning is asserted; the upper bound is set only by hardware and by how many differentiated
instruments can be built, frozen and composed.
velops the reframe and its consequences; Section 3 states the
formal core, revised by what the systems taught; Sections 5
and 6 are the record of what was built and what it measured.
1.4 Contributions
The first edition’s constructs stand: Derived Data Abundance
(𝑛 inputs through 𝑁 instruments yield up to 𝑛
(︁
𝑁 +
(︁𝑁
2
)︁
+ 1
)︁
structured signals, an upper bound on extractable structure
capped by the data-processing inequality), meaning compression (the per-input yield, complementary to the compressionas-intelligence tradition) and Teleological Constellation Training (the same frozen panel as retriever, labeller and per-output
guard). The second edition’s estimator-validity condition
stands. This paper adds the following, each tied to a measured result in Sections 5 and 6.
• The five-sense rule (D4) and the per-atom reading
of the contract. A meaning is asserted for an atom only
when at least five admitted instruments are present for that
atom; three or four lenses are not a meaning and duplicated lenses do not count toward five. Five is the floor, not
the ceiling: there is no upper limit in the construction, and
in practice the number of senses is bounded only by hardware and by the ability to build and compose differentiated
frozen embedders and encoders (Section 3.2).
• The medium principle. Unstructured media are easy because every instrument trained on a medium reads every
input in that medium: the operation is total and only the
perspective is corpus-relative. Structured data are hard because an explicit value shares no medium with any trained
instrument; a serialised row is read as a surface description and the quantity is never measured. The remedy that
worked was to commission an instrument on the structured domain’s own associations (Sections 3.6 and 5.7).
• The association-native database. The calculus as a
storage engine: the constellation as the native record;
no-flatten, fail-closed and grounding-mandatory laws;
content-addressed instruments with determinism probes;
a hash-chained ledger with bit-for-bit reproduction; and
a refusal vocabulary (NOT_IN_CORPUS, OUT_OF_SCOPE,
Insufficient with per-sensor deficits) in which “the corpus
cannot answer this” is a first-class result (Section 5.4).
• The kernel as compression, index and answer path,
with measured kernels on four corpora and the first evidence that a better-differentiated panel makes a smaller
generating set (Section 3.5).
• Structured-data senses, with the recipe that worked (actors on events; reported zeros kept distinct from missing;
native roles that separate twins; identity versus behaviour;
train the relation you ask about; absolute calibration so
the system can return nothing) and the controls that keep
a key from masquerading as a meaning (Section 5.7).
• The meaning-native model, a from-scratch learner
whose entire input and output are readings of frozen senses,
whose reasoning happens between them, and whose refusal is computed by the same senses that fed it, including
the measured behaviour of a predictor that regresses the
mean of a multimodal next meaning and the kernel-first
snap that closes the loop on real meanings (Section 5.9).
• Two further measurement controls: the monotonicity
check that caught a joint estimate falling below its own
marginal, and a known-zero suite that ruled out a proposed
surrogate-centering estimator by showing it manufactured
bits on inputs with provably zero conditional information
(Section 3.8).
• The register of refusals. The calculus returned clean
negatives on five programmes. They are reported as successes of the gate, with the same precision as the positives
(Section 6.2).
The claim is as precise as before and now rests on more.
A frozen instrument panel used as retriever, labeller, runtime guard, kernel miner and sense organ admits a counting
identity with a constructive upper bound, a sufficiency gate
with a data-processing ceiling, a sample-complexity theorem
4
Royse · The Calculus of Association Third edition · 30 October 2026
with measured operating points, and a per-output verifiability
property. It has been run over roughly 10.8 million court opinions, 199,000 clinical records, 955,507 football plays, 105,746
financial time windows, 305,563 research works and 8.19 million legal atoms. In every case where the measured bits did
not reach the outcome’s entropy, it refused and named the
deficit. All of it is bounded by the associations present in the
chosen corpora and by the anchors they touch, and all of it is
auditable.
1.5 How to read the numbers
Every number in this paper is tagged measured or projected.
Measured means the figure was read back from persisted
bytes by me under a full-state-verification discipline: name
the source of truth, execute the real path, reopen the outputs separately, and retain before/action/after evidence at
three or more boundaries with negative controls. Such figures are author-checked and have not been independently
replicated unless the cited record says so. Projected means
a forward estimate. Where a programme’s own policy demands an untouched sealed test before a capability is claimed,
a development-set result is reported as a development result
and nothing more. A refusal or a gate failure, together with
its measured deficit, is a finding, not a failure of the method.
The rest of the paper follows the order in which the work
happened. Section 2 states five principles. Section 3 turns
them into a contract that can be enforced in code. Section 5
follows nine systems, each built on what the last one taught,
through their successes and through the moments the gate
said no. Section 6 lays every result and every refusal side
by side, and Section 7 argues that the field’s competing definitions of intelligence are four views of the one mechanism
those results describe.
2 The Reframe: Senses, Constellations, Grounding and the Ceiling
This section is the conceptual heart of the paper. It states
what Section 3 formalises and what Sections 5 and 6 measure.
It is organised as five principles; the argument for each is
given and the measurement that bears on it is named.
2.1 P1. The instrument: a frozen embedder measures a
corpus’s associations
Let a medium 𝑀 be the set of inputs of one modality (byte
strings of natural language; waveforms; pixel arrays; one table’s rows) and let 𝐷 ⊂ 𝑀 be a corpus. Training produces
𝜑𝐷 : 𝑀 → R
𝑑
such that, for inputs 𝑥, 𝑦 of the kind 𝐷 contains,
⟨︁
𝜑𝐷 (𝑥), 𝜑𝐷 (𝑦)
⟩︁
≈ 𝑓
(︁
PMI𝐷 (𝑥, 𝑦)
)︁
(1)
for some monotone 𝑓 , where PMI𝐷 (𝑥, 𝑦) =
log[︁
𝑝𝐷 (𝑥, 𝑦) / 𝑝𝐷 (𝑥) 𝑝𝐷 (𝑦)
]︁
is the association structure of
the corpus: the log ratio of how often two things occur together to how often they would if independent (Huh et al.,
2024; Levy & Goldberg, 2014). Equation (1) is a statement
about 𝐷’s statistics, not about 𝑥’s bytes. The vector 𝜑𝐷 (𝑥) is
a compressed row of the corpus’s association matrix, indexed
by 𝑥. The embedder does not store the corpus; it stores the geometry of how everything in the corpus related to everything
else.
While the weights change, 𝜑 is a hypothesis under revision and two readings of the same input at different times are
not comparable. Freeze them (𝜕𝜑/𝜕𝜃 = 0) and three things
become true at once. The function is deterministic: the same
bytes give the same vector, which is checkable. Calyx registers a lens only after a determinism probe measures the same
input twice and requires byte-identical output, and a drifting
runtime mints a new lens identity rather than silently reusing
the old (Section 5.4). The function is auditable: its identity is a
content address over (name, weights_sha256, corpus_hash,
output_shape, modality, dtype, norm), so any later reading
can be tied to exactly the instrument that made it. And the
function is total on its medium: it returns a coordinate for every input in 𝑀. A thermometer is a frozen transducer whose
calibration was fixed by contact with reference baths and
which reads any object you put it against. A frozen embedder
is a transducer whose calibration was fixed by the associations in 𝐷 and which reads any input in 𝑀; its reading means
“where this input sits in the web of associations 𝐷 defined.”
The second half of P1 drives everything after it. Because
the operation is total on the medium while the content is
a statistic of the corpus, the two come apart. A legal embedder applied to a clinical note does not fail; it returns the
note’s coordinate in the legal association web, a perfectly
definite quantity that answers “what does this text look like,
read through what legal text co-occurs with.” Whether that
quantity carries information about anything of interest is
an empirical question answered in bits, not a question the
medium settles. This is why the instrument is manufacturable:
the corpus you train on is the perspective you get, and you
can commission a perspective for any axis of association you
can assemble a corpus for. It is also why there is no principled
ceiling on how many instruments a machine can have, which
is the one respect in which it differs from a person.
Three measured facts bear on P1 (Section 6.1). In Leapable
Law’s roster campaign, code, security, biomedical, patent, finance, insurance and scientific-citation encoders each earned
a seat on a legal panel by measured bits about legal outcomes;
the final fifteen-lane production panel is deliberately not a
legal monoculture. The same campaign found that measuring
on truncated heads instead of whole documents scrambled
the rankings of the lanes measured both ways. SPECTER2
looked collapsed on 1,000-character captions, because every
5
Royse · The Calculus of Association Third edition · 30 October 2026
Ohio opinion opens with the same court, docket and judge
boilerplate, and it was the fifth-strongest instrument on whole
opinions. The instrument reads what you put against it, and
a reading of the boilerplate is a reading of the boilerplate.
And the meaning-native model’s pilot read every sentence
of six domains through twelve domain embedders, and every embedder returned a definite coordinate for every atom
whatever its domain.
2.2 P2. The index: one coordinate is not a meaning
Equation (1) says that 𝜑𝐷 (𝑥) is a position in a space whose
geometry was fixed by 𝐷. The axes of that space have no
external referent: dimension 217 of a 768-dimensional embedding is not “legal risk” or “tense” or anything; it is a direction
that happened to be useful for the training objective. Only
relations within the space carry content, and that content is
“these inputs tended to share contexts in 𝐷.” A single reading
therefore tells you where 𝑥 is relative to other members of
𝐷’s world and nothing else. It is an index: a pointer into one
association web. Treating a single embedding as the meaning
of its input is the error that makes a vector database a onelens system. It can answer “which stored items are nearest”
and cannot answer “nearest in what respect, carrying how
much evidence, about what outcome.” A reading from one
instrument with nothing to relate it to is, in Kant’s phrase,
blind (Kant, 1781).
Three measured consequences follow. The meaning-native
model’s pilot found raw slots anisotropic: predicting the
training-split mean alone scored cosine 0.83 against the true
next slot, so a cosine against an uncentred coordinate is not
evidence and every slot had to be centred before anything was
learned. A local text comparison in the research-works corpus
connected a childhood motor-skill study to a gut–brain nutrition review at an abstract coverage score of 0.998 while their
whole-text cosine was −0.107 and their source topics differed;
the system preserves the records and the score and refuses
to present a raw child cosine as semantic confidence. And in
the structured-data programme a frozen descriptive profile of
a financial series, acting as a key, was already perfect on the
identity queries for which forty-two candidate lenses were
later refused. A coordinate that identifies a row by its surface
is a fingerprint, and fingerprints masquerade as meaning until
a control catches them.
2.3 P3. The constellation: meaning is the cross-space
binding
Take an atom 𝑥 (a sentence, a clause, a function, a frame,
one team in one game week, one manager-month) and a
panel Φ = {𝜑1, . . . , 𝜑𝑁 } of frozen instruments over its medium,
trained on corpora 𝐷1, . . . , 𝐷𝑁 . The constellation of 𝑥 is the
typed record 𝐶(𝑥) = {(𝑚, 𝜑𝑚 (𝑥))}𝑁
𝑚=1
, never pooled or concatenated. Its cross-terms are the pairwise bindings 𝜌𝑗𝑘 (𝑥):
a normalised cosine, a pairwise information estimate, or a
concatenation through a frozen adapter. The meaning of 𝑥
under Φ is the relational object
𝑀(𝑥) =
{︂
𝜑𝑚 (𝑥) ↦→ {𝜑𝑘 (𝑥)}𝑘≠𝑚 : 𝑚 = 1, . . . , 𝑁}︂
, (2)
equivalently fixed by the joint coordinate together with all
(︁𝑁
2
)︁
bindings. Read (2) concretely: if the panel is a legal, a
medical, a semantic, a finance and a supply-chain embedder,
then the meaning of the legal reading is the four other readings. The meaning is never the vector itself but where all the
other vectors are. The marginal positions are the signs; the
cross-terms are what is signified.
Why does this produce meaning where one reading produced only an index? Because each instrument’s axes refer
only to its own corpus, but the atom is one thing, and the relation between its coordinate in 𝐷1’s web and its coordinate in
𝐷2’s web is a fact about the atom that neither corpus contains.
“Medically it sits near adverse-event reports; legally it sits
near product-liability complaints; financially it sits near impairment disclosures” is a description of a thing in the world,
not of any one corpus. Gärdenfors (2000) calls this an object
category: regions in several quality domains together with
the correlations between the regions. Osgood et al. (1957)
measured connotative meaning as a profile over many scales.
The panel is that construction on learned instruments at scale.
For a term 𝑡 (the type level), its definition is the characteristic such object over a reference set 𝑅(𝑡),
Def(𝑡) =
(︂
{(𝑐𝑚, 𝜏𝑚)}𝑁
𝑚=1
, {𝜌𝑗𝑘 }𝑗<𝑘
)︂
, (3)
the per-lens centroid–threshold regions (the marginals, indexical) and the characteristic cross-lens correlations (the
bindings, constitutive). An input instantiates 𝑡 when its constellation falls inside the marginal regions and reproduces the
characteristic bindings. The marginal regions alone are a list
of coordinates; the bindings are what make the list a concept.
Worked example: “happy”. Take ClipCannon’s seveninstrument panel and anchor on the affect instrument
(wav2vec2-large, a dimensional arousal/valence/energy
space). A high-valence coordinate is only an index. What defines the input as happy is the constellation at that index: the
prosody register, the visual expression, the semantic content
and, decisively, the bindings among them. Genuine happiness,
sarcasm and nervous laughter can share the affect marginal
yet differ in the affect–prosody and affect–visual cross-terms.
The marginal cannot separate them and the bindings can.
The same construction names a term by anchoring on any
instrument and reading the constellation the others form.
Worked example: a football team-week. Take CalyxCash.com’s football panel: lenses that read plays, rosters,
snap counts, injuries and stat lines, each a small contrastive
encoder frozen on its own kind of row. A play lens alone
identified a team from one of its games 8% of the time. Joined
to a description of who carried out each event (height, weight,
age, experience, draft position, jersey number; never a name),
6
Royse · The Calculus of Association Third edition · 30 October 2026
the same construction identified the team 72% of the time,
and with a defensive view 93% (Royse, 2026l). The identity
was not in any one lens; it was in the binding of what happened to who was on the field. A structured record gains most
of its identity when each event carries its actors. The panel
therefore keeps two lenses per viewpoint, one that reads whoand-how and one that reads how alone, so that the question
can decide which binding to use.
This is also where the thesis of Section 1.1 becomes mechanical. A dictionary defines a word by the constellation of
other words its definition invokes; Def(𝑡) defines a term by
the constellation of other instruments’ coordinates at its index.
They are the same object, meaning as structured association,
and Def(𝑡) is its machine-computable form. The four operations are now explicit: measure is the projection {𝜑𝑚 (𝑥)};
count is the (︁𝑁
2
)︁
cross-terms within an atom and the association graph between atoms; differentiate is the bits-against-areal-outcome contract; compose is the centroid-and-threshold
predicate, the kernel and the guard. Run all four over a panel
anchored to real outcomes and you are computing meaning
rather than retrieving it. What keeps it from being the empty
dictionary-go-round is grounding.
2.4 P4. The anchor and the ceiling: why the system can
refuse
Sections 2.1–2.3 describe how a web of associations can be
measured and bound. None of it escapes Harnad’s merrygo-round on its own: a panel of instruments that define an
atom only by reference to one another is still symbols defined
by symbols. Vincent-Lamarre et al. (2016) made the escape
quantitative. Recursively remove from a dictionary graph the
words that are defined but define nothing, and the dictionary
reduces to a kernel of about 10%; the smallest set from which
everything else is definable by association (a minimum feedback vertex set) is about 1%. Ground that 1% outside language
and the remaining 99% is reachable by association alone.
In the systems described here the anchor is a grounded realoutcome observation attached to an atom: a test that passed
or failed when run; a cell value held by an authoritative structured source; an event coded later as having happened; independent sources asserting the same proposition; the same association re-observed under new evidence; a recorded human
judgement with provenance; the recorded speaker; the 30-day
in-person tie-formation outcome. An anchor is grounded only
when its source is non-blank and its confidence is finite; without grounded anchors every bits figure is tagged provisional.
This is the only place the construction touches non-linguistic
reality, and it is why “intelligence is association” is precise
only as “intelligence is grounded association.” Strip the anchor
and the formula describes a very efficient way of computing
nothing.
Everything above sits under one inequality. For any
grounded outcome 𝑌, any panel Φ, and any deterministic
function 𝑔 of the panel (a predictor, a kernel search, a calibration map, a guard),
𝐼
(︁
𝑔(Φ(𝑋));𝑌
)︁
≤ 𝐼
(︁
Φ(𝑋);𝑌
)︁
≤ 𝐼(𝑋;𝑌), (4)
the data-processing inequality (Cover & Thomas, 2006). No
cross-term, no (︁𝑁
2
)︁
abundance, no model downstream can
know more about an outcome than the panel carries, and the
panel cannot carry more than the corpus. Fano’s inequality
turns the gap into an error floor. The construction therefore measures 𝐼(Φ;𝑌) before anything is trained and compares it to 𝐻(𝑌): the panel is sufficient for 𝑌 if and only if
𝐼(Φ;𝑌) ≥ 𝐻(𝑌), with no slack term. When it is not, the deficit
is split across slots so that the weakest slot is named. This
is the honesty gate, and it has fired in the negative on real
systems: 0.060 bits against 𝐻(𝑌) = 1.585 for whether an Ohio
opinion becomes cited authority, so no judge-outcome product was sold; 0.46 of about one bit for Python pass/fail from
a form-only code panel, so no predictor was trained on it
(Section 6.2).
Here is the first-principles reason the systems do not fabricate. In this construction the Is-It-Valid classifier of Kalai
et al. (2025) is not implicit; it is the frozen panel with per-slot
calibrated thresholds, and abstention is a first-class, scored
output. Equation (4) says which questions the panel can answer; the sufficiency gate says so before the fact; the guard
says so per output after the fact. A citation in Leapable Law is
not generated text but a content address into retained bytes,
validated server-side against what was read in the episode, so
a fabricated case is not unlikely; it is unrepresentable. The behaviour is structural, which is why it transferred unchanged
from law to biomedicine to the meaning-native model.
2.5 P5. The medium: why unstructured is easy and
structured is hard
P1 said the measuring operation is total on its medium while
the perspective is corpus-relative. Natural language is one
medium: a legal corpus, a clinical corpus, a 10-K filing and a
physics abstract are all byte strings of the same kind of thing,
produced by the same kind of process, with overlapping vocabulary, syntax and discourse. Any instrument trained on
text therefore reads any text. This is the whole reason the
panel is easy to assemble for unstructured data: the perspectives differ because their corpora differ, but every perspective
applies to every atom, so the constellation is always fully
populated and the cross-terms are always defined. The same
holds for audio and images. The measured evidence is the
cross-domain admissions of Section 2.1: a finance encoder on
science records, a code encoder on legal records, a biomedical encoder on a legal corpus, each carrying bits about an
outcome of a domain it never saw.
A structured record is a different kind of thing. Its fields
are not latent; they are explicit. A duration of 42, a status of
active, a flag true, a timestamp, a foreign key: each already
is the concept. An explicit value shares no medium with
any trained instrument. There is no corpus of “durations in
7
Royse · The Calculus of Association Third edition · 30 October 2026
general” whose association structure a frozen embedder has
compressed and against which 42 can be read. The value 42
means what the column’s unit and the table’s other rows make
it mean, and that is a statistical dependence to be measured
in bits, not a geometric nearness. Serialise the row into text
and embed it, and the instrument does what P1 says it does:
it returns the coordinate of the description in its text web. The
quantity is never measured; the description is. What comes
back is a key that identifies the row by its surface.
CalyxCash.com measured exactly this. Over the first football seasons, text embeddings of rows scored at chance (0.6%)
on the team-season question, and text and time-series embedders carried 0.03 bits or less about game outcomes against
0.10 for a conventional model. Five pretrained tabular foundation models produced win probabilities correlated 0.984
to 0.996 with one another: one instrument read five times.
Over 105,746 native financial time windows from 55 sources,
forty-two candidate lenses were trained and assayed. Many
were individually excellent at identity retrieval, and none was
admitted, because a baseline built from the frozen descriptive attributes of each series was already perfect on the same
identity queries (Royse, 2026l).
Deterministic encoders of explicit fields (z-score, log, rank,
cyclic, one-hot, hashing, graph-structural signatures) are exact and auditable and are the right way to carry a value into
a constellation. The Calyx builder’s handbook enumerates
twenty of them under the rule embed what is latent, encode
what is explicit, and never embed a value that is already meaningful (Royse, 2026k). But they are rulers: each measures one
declared quantity and encodes no association with anything
else. A ruler does not satisfy P1, because nothing in it was
trained on co-occurrence, so a ruler’s reading has no “position
in a web” for other instruments to triangulate. Since 9 September 2026 the money-intelligence estate has enforced this as a
rule: a lens is valid only if its weights were learned from associations; random-feature, quantile and one-hot transforms
are not lenses and persist only as the exact-value evidence
channel.
What this leaves for structured data is hard, and it was
done. A sense for the structured domain must be commissioned: an instrument trained on the associations among the
domain’s own structured atoms. CalyxCash.com’s lenses are
small two-layer set transformers (Lee et al., 2019) that read up
to eighty tokens of one kind (plays, exposures, observations,
filings) and produce a 64-number vector, trained by contrast
and never on outcomes: records that share a declared relation (same team-season, same manager, same entity across
measurements, same direction path) land close together. The
difficulty is that each table is its own medium, so the manufacturing step that text gets for free must be done per domain
and per relation. The reward is that it works, and that the
controls (a direct-description baseline, held-out actors, several question families) separate a carried key from an inferred
behaviour. Section 5.7 is the record.
2.6 What the five principles make possible
• A designable measurement basis for meaning. Build
the exact association-axes a problem needs by choosing
corpora and freezing, or by training a small contrastive
instrument on the domain’s own rows; each new axis earns
its place only by adding differentiated information.
• Structured supervision from fixed, unlabelled data
at 𝑁 +
(︁𝑁
2
)︁
density, without generating anything, which
places it outside the model-collapse recursion.
• Cross-domain bridging and analogy at scale, through
the transitive cross-terms. The same operator related codechunk and failure-mode, patch and precedent, person and
gathering-format, voice-sample and identity, and actor and
event.
• Per-output, model-free verification. Frozen and deterministic means membership is reproducible and auditable,
so alignment becomes geometry you can check rather than
a scalar you trust, and refusal becomes a computed output
rather than a tuned reluctance.
• A memory that is a kernel: the minimal generating set
of a corpus’s association graph, recall-gated on unseen
queries, doubling as index and answer path, and shrinking
as the panel differentiates.
• Identity-locked, controllable generation. Pin a generator to a named region and it cannot drift out without
failing the gate, whether the target is a voice, a style, a face,
a persona or a legal citation.
• Field mapping. Project a domain’s corpus through the
panel and you get a labelled association graph of that field:
a doctrine’s reading list with a measured recall number,
a disease area’s hypothesis atlas with its rejection ledger,
a money system’s instruments explained through one another.
• A learner that predicts meaning. Train a model on constellations instead of tokens and its input, reasoning and
refusal all live in the constellations’ coordinates; text exists
only at the surface.
2.7 Query-adaptive weighting: the agent steers the
panel
The panel is not searched with a fixed metric. Because every
instrument’s axis of association is named and meaningful, an
agent holding a query can assign each instrument a queryspecific weight and search the weighted combination,
score(𝑥 | 𝑞) =
∑︁
𝑁
𝑚=1
𝑤𝑚 (𝑞) sim𝑚
(︁
𝜑𝑚 (𝑥), 𝜑𝑚 (𝑞)
)︁
, (5)
fused over the per-instrument rankings (weighted reciprocalrank fusion in the running systems; Cormack et al., 2009).
The weight vector lives on the (𝑁 −1)-simplex, so each query
selects a point in a continuous control space whose dimension
grows with the number of instruments. The structured-data
programme sharpened this into a rule. With 57 admitted foot8
Royse · The Calculus of Association Third edition · 30 October 2026
ball lenses at equal weight, the strongest lens was diluted and
the combination lost to it (18% against 37% on the quarterback question). Building a roster per question (start with the
best lens on learning queries, add another only while heldout precision rises, under the redundancy limit) raised the
quarterback question to 40.2%, the coach question to 29.3%,
the opponent question to 47.4% and same-team-same-season
to 92.0% (Royse, 2026l). Fusion is chosen per question, and
admission is per question; both are consequences of the differentiation contract, since reweighting redundant axes adds
no information.
2.8 The boundary that keeps the claim precise
The claim is bounded, and the bound is what makes it strong.
• Grounding, or the dictionary-go-round returns. Association is circular unless it is anchored. The anchor set
is the analogue of the dictionary’s 1% kernel: small, but
the thing that makes the other 99% mean anything. The
data-processing bound (4) is the formal statement of this
ceiling.
• The anchor must be valid, not just consistent. A noiseless oracle can be a wrong one; SWE-bench’s measured
solution leakage and weak tests are the documented case
(Aleithan et al., 2024; Wang et al., 2025). A panel that
matches an invalid oracle reproduces its mistakes with
spurious precision. Validity is audited separately from
flakiness.
• It computes associations that are present in the training corpora. To measure anything true about a target
𝑌, the corpus must contain observations of 𝑌. An axis
the corpus never saw is an axis the panel cannot report,
however many cross-terms are formed.
• The (︁𝑁
2
)︁
abundance is a constructive upper bound
under approximate independence. Two lenses that encode the same associations add few bits; the realised yield
tracks the panel’s effective rank, and the contract reads
“associations between anything, minus the redundant ones,
measured in bits against a real outcome.”
• Cross-lens comparison stays structured. The relationships are scalar (agreement, mutual information); the panel
is never collapsed into a single vector. Flattening was measured, not assumed, to destroy the structure that carries
meaning: 15.9% against 88.9% from identical information
(Section 5.7).
• Fingerprints can pass. A lens that carries a key rather
than a behaviour can clear standalone bits; only the directdescription baseline, held-out-entity tests and multiple
question families catch it. These controls are binding, and
they are how forty-two candidates were refused.
• Definition is operational and relational, not essential.
A term is fixed by where its reference set measures and
how those measurements co-vary, relative to the panel
and corpus: an extensional definition in Bridgman’s sense
(Bridgman, 1927). Change the panel and the definition
changes.
• Geometry can be gamed. A cosine threshold reports
identity only where the instrument’s training objective
made the property a coherent direction (Braun et al., 2025);
used as a training signal, the guard reintroduces Goodhart pressure and must be paired with a held-out check
(Section 3.7).
• Measurement is bounded by the estimator, not only
by the corpus. Mutual-information estimation degrades
with the dimension of the joint space and can fail outright
while returning a plausible number; Section 3.8 states the
controls that catch it and the production instances in which
they fired.
• Structured senses are per domain. P5 makes structured
data hard by construction; it does not make it tractable by
fiat. Each domain needs its own commissioned instrument,
and formal admission in bits is a separate achievement
from retrieval precision (Section 5.7).
The principles say what should happen. But a principle is
only as good as the rule that enforces it, and the rules changed
as the systems pushed back. The next section therefore states
the calculus in the form in which it now runs.
3 The Formal Core
This section states the calculus as it is implemented. Where a
definition changed between the first edition and the running
systems, the systems’ form is given and the change is named.
3.1 Atoms, instruments, slots, constellations
An atom is the smallest independently measured unit of a
source: a sentence, a code unit, a docket entry, a frame window, one source row of a table. An atom keeps its exact source
bytes and its place in the sentence, paragraph, page or record
it came from, so that every original byte can be rebuilt from
its atoms. (The meaning-native model’s intake reconstructed
every byte of a 115,053-document legal corpus from 8.19 million atoms; measured, Section 5.9.) An instrument (lens) is a
frozen, hash-pinned function from a medium to a typed output: Dense (a vector), Sparse (a learned-lexical vocabulary’s
activations), Multi (a token-level late-interaction matrix, kept
token-level), or Absent (an explicit, typed absence, never interpreted as zero). A slot is one instrument’s reading of one
atom. A constellation is an atom’s set of typed slots, kept
separate, together with exact scalar measurements, verbatim
metadata, grounded outcome anchors and a provenance reference. Nothing is averaged into anything else. Pooling a Multi
9
Royse · The Calculus of Association Third edition · 30 October 2026
slot, concatenating the panel or storing only a fused score is
defined in the engine’s doctrine as a foundational failure that
must fail closed, and a kernel member is a constellation, never
a vector.
A sense is an instrument that has passed the differentiation
contract (Section 3.2). Five registrations are not five admissions. A deterministic encoder of an explicit field is a ruler,
not a sense (Section 2.5); its value enters the constellation
as an exact scalar beside the slots and is measured against
anchors in bits.
3.2 The differentiation contract (D1–D4) and the fivesense rule
For a grounded outcome 𝑌 the panel’s information is a chain
of conditional gains,
𝐼(𝑌;𝜑1, . . . , 𝜑𝑁 ) =
∑︁
𝑁
𝑖=1
𝐼
(︁
𝑌;𝜑𝑖

𝜑1, . . . , 𝜑𝑖−1
)︁
, (6)
and a second instrument is a second perspective exactly when
its conditional term is positive. Information is not additive
across instruments. A redundant instrument carries the same
bits and contributes nothing after the first; a synergistic pair
carries little alone and much together. Whether an instrument
adds information is not visible from its medium, its name, its
training domain or its standalone score; it is visible only in
the conditional term, measured. The contract makes this
operational. A panel is differentiated when four conditions
hold.
D1 Distinctness. For all admitted 𝑖 ≠ 𝑗 the redundancy of
readings is at most 0.6. In the reference measurement
this is the normalised mutual information between the
two instruments’ cosine-to-centroid readings over the anchor sample (the form that admitted Leapable Law’s fifteen lanes). CalyxCash.com’s structured-data registry uses
Spearman 𝜌 ≤ 0.6 on fixed seeded pairs, preceded by an
analytic check for monotone twins (raw, log, min–max,
z-score and rank versions of one stream bin to identical
alphabets and are one lens, not five) and followed by a
nested likelihood-ratio binding test (Section 3.8).
D2 Marginal information. For all admitted 𝑖, 𝐼(𝑌;𝜑𝑖
|
𝜑1, . . . , 𝜑𝑖−1) ≥ 0.05 bits about a grounded anchor, on the
lower confidence bound. It is measured on the instrument’s reading of the atom’s chunks (each document read
in chunks and represented by its MaxSim profile against
landmark documents, never by one pooled vector) with the
mixed continuous–discrete KSG estimator (Kraskov et al.,
2004; Ross, 2014) (𝑘 = 3) on a balanced anchor sample of at
least 50 with a subsample confidence interval. In the roster
that admitted Leapable Law’s lanes, “beyond the panel”
was scored as the lane’s bits discounted by one minus its
largest redundancy with the lanes already kept. Below the
sample floor the verdict is UNDERPOWERED, a third state
that says nothing for or against the lens.
D3 Frozen. For all 𝑖 and all phases (match, train, evaluate,
serve), 𝜕𝜑𝑖/𝜕𝜃 = 0. A different runtime is a different instrument.
D4 Five senses, as a floor. A meaning is asserted for an atom
only when at least five admitted instruments are present
for that atom. Three or four lenses are not a meaning; duplicated lenses added to reach five do not count; a family
whose corpus cannot supply five senses is reported as a
named sensory gap, never served and never forced.
D1 says what “a different perspective” means: the readings
must not move together. D2 says what “benefit to the system”
means: bits about reality beyond what is already there. D3
is what makes a reading a measurement. D4 is the reason
the construction yields meaning rather than an index: with
fewer than five admitted perspectives the leave-one-out reading of (2) has too little to triangulate against. The systems
that tried to serve three- and four-lens meanings (the football quarterback and opponent-season questions) now refuse
pending recommissioning rather than serve them.
Five is the minimum, not the maximum. D4 sets a
lower bound and nothing else. The construction places no
upper limit on the number of senses: every additional instrument that clears D1–D3 adds a conditional term to (6) and
𝑁 new cross-terms to the constellation. Leapable Law runs
fifteen admitted lanes; Context Graph runs thirteen instruments; the civic-matching slate is designed for twenty-one;
the CalyxCash football programme admitted 57. In practice
the ceiling is set by two things only. The first is hardware:
every lens costs memory, accelerator residency and measurement time, which is why Leapable Law rations awards in bits
per GiB of pinned index (Section 5.5). The second is the supply of differentiated instruments: the ability to build, freeze
and compose embedders and encoders whose training associations genuinely differ. Five senses is where meaning begins,
not where it ends.
The multi-view learning tradition proved the strong form
long ago: when two views are conditionally independent
given the label, any weak hypothesis can be boosted from
unlabelled data (Blum & Mitchell, 1998; Dasgupta et al., 2001;
Sridharan & Kakade, 2008). A differentiated panel is multiview learning carried onto commissioned, frozen instruments.
The practical consequence is the one the dictionary predicts:
with enough independent views, a few grounded examples
suffice to label the rest.
Three further rules travel with the contract in the running
systems. Admission is per question: a lens earns its place on
a stated question, and the roster for a question is chosen on
learning queries only (Section 2.7). No sense reads the answer
sheet: a lens that reads the record its anchor was taken from,
or the label’s siblings, is reading the answer, and its reading is
not a sense. Thresholds are never tuned toward a gate: the 0.05-
bit floor, the 0.6 ceiling, the 50-sample floor and the five-sense
minimum are constants of the contract, fixed in Calyx’s assay
crate (Royse, 2026a), and progress is measured by clearing
10
Royse · The Calculus of Association Third edition · 30 October 2026
them.
3.3 Derived Data Abundance and the data-processing
bound
Let 𝐷 = {𝑥𝑖 }
𝑛
𝑖=1
be a fixed corpus and Φ a panel of 𝑁 frozen,
approximately independent instruments. The derived dataset
materialises every per-instrument projection, every pairwise
interaction, and (for a code substrate) a graph-foundationality
scalar:
|𝐷
′
| = 𝑛
(︃
𝑁 +
(︃
𝑁
2
)︃
+ 1
)︃
. (7)
The per-input yield 𝑁 +
(︁𝑁
2
)︁
is 28 at 𝑁 = 7, 91 at 𝑁 = 13, 120
at 𝑁 = 15 and 231 at 𝑁 = 21; the foundationality term adds
one more where a graph scalar exists (92 for Context Graph
at 𝑁 = 13; 121 for Leapable Law at 𝑁 = 15). Equation (7) is
a structural upper bound under approximate independence.
The (︁𝑁
2
)︁
term is realised only under approximate orthogonality. In practice embedders trained on overlapping corpora are
correlated, so the effective panel rank (the participation ratio
over the cross-instrument covariance spectrum) is smaller
than 𝑁 and the realised pairwise yield falls below (︁𝑁
2
)︁
. CalyxCash.com’s 65-candidate football lens set, 57 admitted,
behaved like about 21 independent instruments (measured,
Section 5.7). Pairwise decorrelation does not certify the bound:
three instruments can be pairwise uncorrelated yet jointly
dependent, so D1 bounds redundancy without certifying joint
independence. The honest figures to report alongside the
nominal count are the effective rank and the measured cumulative gain ∑︁
𝑖 Δ𝐻𝑖
, and only when the estimator producing
them has passed its validity checks (Section 3.8).
Equation (7) counts signals, not information, and the distinction is (4): for any external target 𝑌 and any deterministic feature 𝑓 of the frozen panel applied to the corpus,
𝐼(𝐷;𝑌) ≥ 𝐼
(︁
𝑓 (Φ(𝐷));𝑌
)︁
, with equality only when 𝑓 is a sufficient statistic. DDA does not create information; it re-exposes
latent information in a form a downstream learner can use.
Its operative value is sample-complexity reduction. By prestructuring the manifold into up to 𝑁 +
(︁𝑁
2
)︁
+ 1 differentiated
coordinates, a learner reaches a target from far fewer labels
than the raw input would demand. “Abundance” names an
abundance of usable, pre-structured coordinates, never an
abundance of information beyond the 𝐼(𝐷;𝑌) that (4) caps.
At production scale the identity is a live inventory rather
than a formula. Leapable Law’s weave over 109,133 opinions at 𝑁 = 15 materialised 7,530,177 cross-term rows and
1,343,074 association edges, all generation-scoped, all readable back from physical storage and attributable to the pair of
instruments that produced them. The biomedical build over
198,993 records materialised 13,133,538 cross-signal agreement terms and 2,435,817 directed edges. The meaning-native
model’s full legal corpus produced six per-instrument association graphs with 381.6 million typed edges (all measured;
Section 6.1).
Meaning compression is the ratio view of (7): MC(Φ, 𝐷) =
|𝐷
′
|/raw(𝐷) = 𝑁 +
(︁𝑁
2
)︁
(+1) per input. Conventional compression asks how few bits a fixed content can be squeezed
into; meaning compression asks, for a fixed amount of raw
data, how many structured supervisory signals can be extracted. It is a yield rather than a reduction, dual to and
complementary with the Kolmogorov/Shannon sense that
Delétang et al. (2024) and Huang et al. (2024) tie to capability
(Table 1). The second sense of the phrase, which the first
edition left implicit and the kernel makes exact, is that the
minimal set of associations from which all the others can
be derived is computable once the associations are numbers.
That set is the kernel (Section 3.5), and on the corpora measured so far it is 10–14% of the records.
Table 1. Meaning compression alongside the conventional compression axes. The measures operate on different input/output pairs and
are complementary; the two meaning rows are the same calculus
read in opposite directions.
Axis Input → output Canonical techniques
Bit raw bits → compressed
bits
gzip, FLAC, PNG,
arithmetic coding
Weight parameters → accuracy at
those parameters
GPTQ, SparseGPT,
distillation
Activation peak runtime memory →
quality at that memory
KV-cache quantisation
Meaning
(yield)
one raw input →
𝑁 +
(︁𝑁
2
)︁
(+1) labelled
signals
DDA (this paper)
Meaning
(kernel)
a corpus of constellations
→ minimal generating
subset at recall ≥ 0.95
Lodestar (Sec. 3.5)
Scope of the collapse-silent claim. Collapse needs a
generator-in-the-loop recursion 𝐷𝑡+1 ∋ 𝑥˜ ∼ 𝑝𝜃𝑡
. DDA never
instantiates one: each 𝜑𝑚 (𝑥) ∈ 𝐷
′ depends only on a real
𝑥 ∈ 𝐷 and on frozen parameters, so 𝐷
′
is a decomposition of
𝐷 rather than a sample from a generator. The precondition of
the collapse theorems (Alemohammad et al., 2024; Dohmatob
et al., 2024; Shumailov et al., 2024) fails, and they say nothing
about this configuration. This is a scope argument, not an
immunity theorem; inference-time best-of-𝐾 selection and
embedder-mediated curation have different feedback structures and stay out of scope. Three of the running systems
derive their kernels, labels and training targets from DDA
over fixed corpora and no generator. The meaning-native
model, which does generate, re-measures its own output with
the same frozen instruments and refuses what they do not
accept, so its generated atoms never re-enter the base as real
ones.
3.4 The sufficiency gate
A panel may support a grounded claim about an outcome
only if
𝐼(Φ;𝑌) ≥ 𝐻(𝑌) : (8)
11
Royse · The Calculus of Association Third edition · 30 October 2026
the information the instruments jointly carry about the outcome must meet or exceed the outcome’s own entropy, with
no slack term. When the gate fails the system returns Insufficient with a per-instrument bit deficit (the shortfall split across
slots inversely to each slot’s marginal bits) that says which
lens is short and by how much: a to-do list, not an apology.
The gate is evaluated before anything is trained, because by (4)
nothing trained afterwards can exceed it. Where the gate has
not been passed, every downstream figure is tagged provisional and no prediction is sold. This is the machine form
of the Critique’s limit on reason: there is no omniscience,
because the panel cannot carry more bits than the corpus
holds about the anchor, and the honest system says so with
the deficit named.
3.5 Weave and kernel: the association graph, its minimal generating set, and memory
A corpus of constellations has a directed association graph:
an edge from 𝑦 to 𝑥 when 𝑥 is definable from 𝑦 by association
above a confidence threshold. It is realised per lens as nearest
neighbours and aggregated across lenses (an edge appearing in at least two admitted lenses; or, in the meaning-native
model, one full graph per sense with typed evidence paths that
remember which instrument made each hop). Calyx’s Loom
subsystem weaves it, within each atom (the cross-terms) and
between atoms, under generation-scoped acceptance: readers
can only ever see a fully accepted graph generation whose
row counts and digests survived independent physical readback, so a build crash cannot leak a half-graph. Layered on the
geometric weave, the systems keep typed overlays built from
the sources’ own relations rather than from proximity: 28,834
judge-authored citation edges among 9,158 Ohio opinions,
with 119,463 frontier edges (citations that exit the corpus)
recorded as named boundary crossings rather than silently
dropped; and a typed biomedical relationship graph of 7,928
concept nodes and 116,753 edges (measured). The frontier is
the honest edge of the known world, and the system draws
the map with the edge on it.
The kernel of the graph is its minimal generating set: an
approximate minimum feedback vertex set seeded from the
top fraction of nodes by
𝑠(𝑣) = 0.40 deg ˆ︃(𝑣) + 0.40 btwˆ︃(𝑣) + 0.20 grounded(𝑣), (9)
augmented until it reproduces the full graph’s nearestneighbour structure (Lodestar). It is accepted only when
kernel-only retrieval recovers held-out queries at recall ≥ 0.95
against the full index, on queries never used to build it. The
gate matters in both directions. A kernel refined on 1,000
queries scored 97% on those queries and 86% on unseen ones;
it took 6,000 refinement queries to generalise (measured, CalyxCash.com football). And a recall gate that accepted a wallclock sentinel seed was found and closed, because a “durable”
recall proof that cannot be reproduced is not a proof.
0 5 10 15
Financial set, 10
lenses (𝑛=1,200)
Financial set, 7 lenses (𝑛=1,200)
Football team-weeks (𝑛=15,126)
Biomedical records (𝑛=198,993)
Criminal-procedure
doctrine (𝑛=3,282)
Cuyahoga opinions (𝑛=12,596)
13.8
14.7
11.9
11.0
10.1
10.3
kernel size, % of records
measured dictionary kernel MinSet
Figure 2. Measured kernel sizes as a fraction of each corpus (all
recall-gated on held-out queries). The dictionary’s grounding kernel
(about 10%) and minimum grounding set (about 1%; Vincent-Lamarre
et al., 2016) are shown for reference. On the financial set the kernel
shrank from 14.67% to 13.83% when the graph was broadened from
seven to ten differentiated lenses.
Measured kernels (all author-checked readbacks; Figure 2): 1,298 of 12,596 Cuyahoga opinions (10.3%; recall 1.0
over 63 held-out queries against the 0.95 gate; groundedness
1.0); 331 of 3,282 opinions in a criminal-procedure doctrine
(recall 1.0, 𝑛 = 17); an 88-member kernel over one judge’s
862 authored opinions; 21,954 of 198,993 biomedical records
(11.0%; perfect held-out neighbour recall); 1,796 of 15,126 football team-weeks (12%; 96% of true top-ten neighbours recovered while scanning 18% of the store); and, on 1,200 financial
development records, 176 → 166 members (14.67% → 13.83%)
when the graph was broadened from seven to ten differentiated lenses, while a narrow two-lens graph grew from 257
to 311 under the same gate. The last pair of numbers is the
kernel-side signature of P3: kernel size is a property of the
graph’s differentiation, not of retrieval quality, and a better
panel makes a smaller generating set. Whether that holds
universally is a projection; it held on every corpus where it
was tested.
The kernel is three things at once, which is why “memory
is the kernel” is a design rule rather than a metaphor. It is
a compression: the minimal generating core, 10–14% of the
records on the corpora measured so far, with the projection
toward the dictionary’s 1% as the panel differentiates. It is
an index: route queries kernel-first, then walk edges outward
with hop attenuation (0.9 per hop in Leapable Law). And it
is an answer path: when Leapable Law answers a doctrinal
question, the answer is not generated prose ranked by similarity. It is a hop chain through named physical constellations,
each hop carrying its edge provenance and ledger reference,
each endpoint reopenable to its stored bytes. The same construction repeats above the atom: recurring ordered groups of
constellations are motifs, groups of motifs are skills, and each
level has its own graph and its own kernel. The measured
12
Royse · The Calculus of Association Third edition · 30 October 2026
origin is the avatar work in which about 12,000 frame constellations yielded 188 micro-expressions that recombined, under
per-frame guards, into expressions no source clip contained
(Section 5.1). The shipped form is Context Graph’s chunk
→ label → skill → ability hierarchy (399,777 chunks → 491
labels → 128 skills; Royse, 2026d). A skill is a constellation of
constellations.
3.6 Instruments for structured data
P5 (Section 2.5) says a structured domain needs its own commissioned instrument. The form that worked is stated here
as a recipe, because it was run twelve times across domains:
football, money-fund managers, 55 native financial series
sources, campaign finance, lobbying, legislation, regulations,
labour statistics, bond-market aggregates and research works
(Section 5.7).
1. Define the record and the token: team-week and play;
manager-month and reported exposure; time window and
observation; filing and field; work and child reading.
2. Bind actors and clocks to every token: typed categorical identities (domain-separated hashed dictionaries,
never magnitudes), roles (bid versus ask; whole universe
versus product family), scope, and every native clock with
its precision. Never invent a time zone or a date. Keep
a reported zero distinct from a missing cell; a zero is an
event and a gap is not.
3. Freeze the split with lineage groups and inherited sealed
finals before looking at any score. Naive hashing leaked
610 protected rows in one audit; only “inherited interval
families” leaked nothing.
4. Build many viewpoints per record, with who-and-how
lenses beside how-only lenses, plus five to ten honest time
views (recent change, trend, acceleration, seasonal phase,
persistence, event spacing, actor turnover, publication age,
capture age), each conditioning-only until it earns bits.
5. Train small lenses by contrast on the declared relation (same actor; same entity across measurements; same
direction path; same source-date relation): a two-layer set
transformer, 64-dimensional output, 20–60 epochs, fixed
seeds, one GPU job at a time; freeze and hash.
6. Ask grounded questions with exhaustive truth (identity, cross-measurement, behavioural predicates, relations), with the scarcity exception: when the truth has
fewer than ten answers the system must return all of them
and nothing else, and when it has none the system must
return nothing.
7. Choose a roster per question on development data only:
at least five distinct families, Spearman 𝜌 ≤ 0.6.
8. Calibrate stopping with a global absolute cosine cutoff
learned on training data across all sources, so that the
system can say “nothing here.” Relative cutoffs (gap from
the best result) collapse when a calibration query has no
true match.
9. Run the controls that catch a key: a direct-description
baseline; an exact native-key lookup; held-out actors; several question families. (A lens perfect at identity scored
3.7% at finding another actor with the same behaviour.)
10. Measure admission with the nested all-other statistic
(Section 3.8), effective sample sizes and the ledger; derive
and gate the kernel on unseen queries; open the sealed
test once and report every source, stratum and failure.
Two of the steps are the principle made specific. Step 2
is why a deterministic encoder given byte-identical inputs
cannot recover a distinction that is not in its inputs. Kraken’s
BTC bid and ask were identical in every view until the field
role was added, after which every one of 10,530 lost slots
was recovered; more epochs cannot help, and the fix is information in the input. Step 5 is why the quality of the model,
in the exact sense of what it is trained to notice, made the
difference. The same data, with a lens trained for the right
relation, moved from 4.7% to 100% on direction-path retrieval
and from 78.7% to 100% on a source-date relation (measured;
Figure 4).
3.7 Teleological Constellation Training and the guard
For a subject 𝑃 and a modality set M with a reference set 𝑅𝑚
and a frozen instrument 𝜑𝑚 per modality, the constellation
centroid set is𝐶(𝑃) = {(𝑚, 𝑐𝑚) : 𝑚 ∈ M}. Each 𝑐𝑚 is a frozen
unit-norm centroid, double-normalised (per-sample 𝐿2, then
the mean, then 𝐿2 again), with samples of norm below 10−6
excluded and a leave-one-out cosine below 0.85 flagged as
degenerate. DDA produces the projections it is built from,
Phase 2 targets it, and Phase 3 verifies it.
Phase 2. The training objective is
L (𝜃) = Lgen +
∑︁
𝑚∈M
𝜆𝑚
(︁
1 − cos(𝜑𝑚 (𝑦ˆ), 𝑐𝑚)
)︁
. (10)
Gradients flow through 𝑦ˆ into 𝜃, never into 𝜑𝑚 or𝑐𝑚; centroid
hashes are checked before and after. When the backbone is
inference-only, Phase 2 reduces to best-of-𝐾 selection. When
the learner is the meaning-native model, Phase 2 is the whole
training objective: the model predicts the next constellation
slot by slot and is scored by the frozen instruments.
Phase 3. The runtime guard is
𝐺𝜏
(︁
𝑦ˆ;𝐶(𝑃)
)︁
= ⊮
[︂
∀𝑚 ∈ M : cos(︁
𝜑𝑚 (𝑦ˆ), 𝑐𝑚
)︁
≥ 𝜏𝑚
]︂
, (11)
per-output, 𝑂(|M | · 𝑑max), with no auxiliary learned model,
and deterministic given the tensors. Each 𝜏𝑚 is calibrated
before deployment to a same-session-band floor (the 10th percentile of authentic-sample cosines on a disjoint calibration
set) or, in Calyx’s Ward subsystem, by conformal calibration
to a chosen false-accept rate (Angelopoulos & Bates, 2023),
so the guard’s strictness is a number you pick. Each required
slot is scored independently against its own threshold; there
is no averaged gate that a strong score on one slot can sneak
13
Royse · The Calculus of Association Third edition · 30 October 2026
past. Verdicts are typed: accept, new-region (learn), quarantine, refuse. Every returned output carries a cosine trace, the
instrument weight hashes, the centroid hash, the threshold
set, the decision and the attempt count: the audit record that
makes the guard verifiable after the fact.
Theorem 1 (constructive sample complexity). Under the threephase structure the subject-specific sample footprint is 𝑇 (𝑃) =
𝑂
(︁∑︁
𝑚 𝑛𝑚
)︁
= 𝑂(|M | · 𝑘), independent of |𝐷|. The bound is
constructive; its empirical content, that 𝑛𝑚 ∈ [10, 102
] suffices
for a stable centroid, rests on the measured operating points
of Section 5.1 (a 50-clip voice centroid; a nine-instrument style
centroid over 2,698 memories).
Theorem 2 (per-output verifiability). 𝐺𝜏 is a deterministic
𝑂(|M | · 𝑑max) geometric test that admits no auxiliary learned
model. Scalar-reward alignment (Bai et al., 2022; Ouyang
et al., 2022; Rafailov et al., 2023) does not furnish this property, because it optimises an expectation and ships no frozen
threshold against which each output is accepted or rejected
at inference without extra learned machinery.
When the guard is well-posed. “Model-free” means no
auxiliary learned component; the frozen instrument is itself a
trained network and the guarantee is conditional on it. Any
acceptance test optimised against hard enough can be satisfied
off-manifold. Phase 3 is a filter on independently generated
candidates rather than a gradient pressure, 𝜏 is calibrated to a
percentile rather than pushed toward 1, and guard-passing
off-manifold outputs are detectable after the fact from the
trace. A cosine threshold reports identity only when the encoder was trained so that the property is a coherent direction
on the sphere (Braun et al., 2025): a speaker-verification encoder scoring speaker identity is the strong leg (0.961), while
style and face guards on general-purpose encoders are weaker
evidence. The meaning-native model’s guard adds a fourth
observation. A predictor that regresses the mean of a multimodal next meaning produces a point off the manifold of
real constellations, so a well-calibrated guard refuses every
unsnapped generation (0.0%) while accepting 62.1% of authentic round trips and 78.3% of kernel-snapped ones (measured;
Section 5.9). That is the gate working, and it is also the measurement that tells the next design what to change.
3.8 Estimator validity: what the measurement apparatus can and cannot measure
The contract admits instruments by measured bits, so a claim
about the panel is only as sound as the estimator that produced it. Three controls bound that soundness, and each has
fired in production. A fourth route avoids density estimation
altogether.
The monotonicity check. Mutual information is monotone
under the addition of variables: for any panel and outcome,
𝐼(𝜑1, . . . , 𝜑𝑁 ;𝑌) ≥ max
𝑖
𝐼(𝜑𝑖
;𝑌) (12)
by the chain rule (6) and the non-negativity of conditional
mutual information. Any panel-level estimate that falls below
the largest single-instrument estimate on the same sample
is an estimator artifact, not a measurement. It fired. Over
the 12,596-opinion legal corpus with ten frozen dense instruments, a strict KSG (𝑘 = 3) estimator at balanced 𝑛 = 192
against a three-class citation outcome (𝐻(𝑌) = 1.585 bits)
returned a best single-instrument estimate of 0.303 bits and a
joint ten-instrument estimate of 0.060 bits. The joint space of
ten dense instruments is on the order of 104 dimensions, and
𝑛 = 192 is far below what any 𝑘-nearest-neighbour density
argument requires there; the marginals are well-posed and
the joint is not. A sufficiency verdict computed from a joint
estimate that violates (12) is refused rather than reported. D2
is unaffected, because each admission decision is a conditional
comparison, and D1 is unaffected, because the redundancy
audit is pairwise. What is unavailable at these sample sizes is
the aggregate claim “this panel carries 𝐵 bits.”
The known-zero suite. A proposed replacement for
the conditional-information gate, observed-minus-localsurrogate centering, was tested on the meaning-native
model’s real 1,008-row calibration and 600-row confirmation
geometry. The candidates were five deterministic functions
of the conditioning block: a copy; a frozen-closure copy; a
reflected and negated copy; a copy scaled by two; and a 45-
degree pair rotation. Each has 𝐼(𝑋;𝑌 | 𝑍) = 0 by construction for any anchor distribution. The copy and reflection
controls had exactly zero unshuffled gain, and none of the
ten unshuffled estimates exceeded 0.05. But subtracting the
surrogate median manufactured more than 0.05 bits in 30
of 40 candidate-setting cells (up to 0.69 bits for the scaled
copy). Verdict: SURROGATE_CENTERING_UNUSABLE_ON_
THIS_POPULATION (measured, 25 October 2026). The suite
is retained for any future estimator proposal; passing it is
necessary, not sufficient.
The nested all-other statistic. For categorical readings
the structured-data programme computes, for each candidate
lens 𝑋 given the exact tuple 𝑍 of every other present lens, the
nested likelihood-ratio statistic
𝐺
2 = 2
∑︁
𝑥,𝑦,𝑧
𝑛𝑥 𝑦𝑧 ln
𝑛𝑥 𝑦𝑧 𝑛𝑧
𝑛𝑥𝑧 𝑛𝑦𝑧
, (13)
with effective sample sizes (correlated observations count for
less; 150,547 comparison pairs reduced to 4,074 with fully disjoint histories), a frozen three-bin alphabet so that degrees of
freedom stay small, multiplicity correction tied to an appendonly ledger of every test ever run, and a real-value control
that a duplicated lens contributes exactly zero against its
copy. Across 4,747 statistics the conditioning was sparse (full
twelve-view contexts were mostly singletons). Smaller complementary five-lens rosters cut the singleton fraction from
about 85% to 42–45%, and 510 of 995 roster values reached 0.05
bits against 39 of 995 in the full panel. The verdict on 14 October 2026 was plain: zero lenses formally admitted for financial,
14
Royse · The Calculus of Association Third edition · 30 October 2026
native or record meaning, because valid finite-sample inference, effective multi-way dependence, confidence intervals
and the complete execution ledger did not yet exist. Retrieval
at 100% and admission in bits are different achievements, and
the programme keeps them separate.
The estimator-free route for identity. Where the question is how much information a panel carries about which
item is being sought, Fano’s inequality converts a measured
error rate directly into a bound. For identification among 𝑁
candidates at error probability 𝑝𝑒 ,
𝐼(Φ;𝐷) ≥ (1 − 𝑝𝑒 ) log2 𝑁 − 𝐻𝑏 (𝑝𝑒 ), (14)
where 𝐻𝑏 is the binary entropy. A panel that resolves the correct item among 𝑁 = 109,133 at 𝑝𝑒 = 0 demonstrably carries at
least log2
109,133 = 16.74 bits about identity, with no density
estimate and no sample floor beyond the held-out query set.
Where an exact-recall gate is already part of the publication
path, the capacity measurement is a free by-product.
The present status of joint panel bits is therefore this: perinstrument admission is sound; pairwise redundancy is sound;
identity capacity is sound; the aggregate outcome-bits figure
is provisional pending an estimator that can carry the dimension, and two production proposals for such an estimator
have been refused by the framework’s own controls. The
remedies under test are projection of each instrument onto
a low-dimensional discriminative direction before the joint
estimate; variational lower bounds of the InfoNCE family (van
den Oord et al., 2018), read through usable information (Xu
et al., 2020), which yield a bound rather than a point estimate;
and a restricted exact-context lower bound that cleared onebit and XOR controls across five seeds while leaving zero-CMI
controls at zero (measured).
3.9 The design invariants that make the numbers believable
Five rules are enforced in code and in the acceptance process,
not in documentation, and every measured figure in this paper
passed through them.
• Grounding is mandatory. Every claim is measured
against anchored real outcomes; anything ungrounded
is tagged provisional and never presented as trusted.
• No-flatten. Slots stay typed and separate end to end: storage, search, graph, kernel, guard, ledger, reproduction.
• Fail closed. Unknown lens, shape mismatch, uncalibrated
guard, missing data, non-finite value, CPU fallback for a
GPU instrument: each produces a structured typed error
{code, message, remediation}. There is no silent fallback
anywhere. A quantised instrument whose kernels would
fall back to CPU is refused (CALYX_ONNX_QUANT_CPU_
FALLBACK), because a lens that changes runtime is a different instrument.
• Append-only provenance. Every measurement, weave,
kernel build, guard verdict, answer and refusal appends to
a hash-chained ledger with periodic Merkle checkpoints.
Any grounded answer carries an identifier and can be rederived and compared by hash; superseded conclusions
are kept and labelled beside their corrections.
• Full-state verification. A result counts only when the
real path was executed and its persisted state was read back
separately at three or more before/action/after boundaries
with negative controls. Tests, return values and claimed
success alone are insufficient. “Author-checked” is said for
one’s own readback; “verified” is reserved for independent
replication.
4 Related Work
Data wall and collapse. Villalobos et al. (2024) and Longpre
et al. (2024) frame the stock-and-accessibility problem. Shumailov et al. (2024), Dohmatob et al. (2024) and Alemohammad
et al. (2024) establish irreversible drift under the generator
recursion; the cited mitigations, accumulation (Gerstgrasser
et al., 2024) and verification (Feng et al., 2024), stay inside it.
DDA’s signals are frozen measurements of real inputs, so the
recursion precondition does not hold (Section 3.3).
Compression as intelligence. Delétang et al. (2024) run
large language models as general compressors, and Huang et
al. (2024) report a near-linear relation between compression
ratio and capability across 31 models (Pearson correlation
about −0.95). The standard taxonomy of bit-, weight- and
activation-compression measures economy of output relative
to a same-modality input; none measures labelled-signal yield
per input or the minimal generating subset of a corpus. Meaning compression is proposed as a complementary axis, in both
senses (Table 1).
What an embedding is. Harris (1954) and Firth (1957)
stated the distributional hypothesis; Levy and Goldberg (2014)
showed that skip-gram with negative sampling factorises a
shifted PMI matrix; Huh et al. (2024) argue that networks
trained with different objectives on different data converge toward a shared statistical model whose kernel approaches PMI
over latent events. Equation (1) and the reading of a frozen
embedder as a measuring instrument rest on these. The convergence result also licenses a multi-instrument panel to be
read as coordinates against one underlying association structure, and the cross-panel triangulation used in the systems
(a disjoint panel re-encoding the same artifacts and reaching
the same verdict) is a local test of it.
Multi-view learning and co-training. The closest theoretical ancestor of the differentiation contract is multi-view
learning. Blum and Mitchell (1998) prove that conditionally
15
Royse · The Calculus of Association Third edition · 30 October 2026
independent views let any weak hypothesis be boosted from
unlabelled data; Dasgupta et al. (2001) give PAC bounds in
terms of inter-view agreement; Sridharan and Kakade (2008)
recast the assumption information-theoretically. What is new
here is not the combinatorics but three engineering moves:
the views are commissioned, frozen instruments designed by
choosing a corpus or training a contrastive encoder on a domain’s own rows; the same frozen panel is reused as retriever,
labeller, runtime guard, kernel miner and sense organ; and
the contract is enforced in bits against grounded outcomes,
with the five-sense floor.
Mutual-information estimation and usable information. The contract is evaluated with the Kraskov–Stögbauer–
Grassberger estimator (Kraskov et al., 2004) in Ross’s mixed
discrete–continuous form (Ross, 2014), whose bias and variance degrade with the dimension of the joint space. Xu et al.
(2020) define usable information under computational constraints, which is the correct object when the question is what
a bounded learner can extract rather than what the corpus
contains; InfoNCE-style bounds (van den Oord et al., 2018)
are the variational route. Section 3.8 takes this literature as
the basis for the validity preconditions on any panel-level bits
figure and reports three production instances in which the
preconditions caught a failure.
Symbol grounding, the dictionary and the lexicon.
Harnad (1990) posed the symbol grounding problem; VincentLamarre et al. (2016) quantified the dictionary’s grounding
kernel (about 10%) and minimum grounding set (about 1%);
Steyvers and Tenenbaum (2005) show the mental lexicon is
a small-world association graph grown by differentiation.
These are read as the empirical backbone of “intelligence
is grounded association,” and the kernel construction of Section 3.5 is their operational form on arbitrary corpora. Coelho
Mollo and Millière (2023) pose the same question for embeddings as the vector grounding problem; the answer here is
the anchor and the sufficiency gate.
A geometric, operational, relational theory of meaning. Gärdenfors (2000, 2014) models concepts as regions
in quality domains together with the correlations between
regions, which maps onto frozen instruments, per-question
weights and cross-terms, and onto prototype theory’s centroids (Rosch, 1975). The relational half of the claim is structuralist (de Saussure, 1916), distributional (Firth, 1957) and
inferential-role (Block, 1986) in spirit. Osgood et al. (1957)
already measured connotative meaning as a profile across
many scales. Defining a concept by the operations that measure it is operationalism (Bridgman, 1927), whose known
cost, instrument- and corpus-relativity, is stated in Section 2.8
rather than evaded. The discrete-feature limit is componential
and decompositional semantics (Katz & Fodor, 1963; White
et al., 2016), and Du et al. (2025) report that frozen multimodal models recover stable, interpretable concept dimensions aligned with human judgement. None of this prior
work composes a single frozen panel as retriever, labeller,
guard and sense organ over identical instances, enforces an
information-theoretic differentiation contract over the crossterms, or trains a learner over constellations.
Why language models hallucinate. Kalai et al. (2025)
show that fabrication is misclassification in an Is-It-Valid problem and is sustained by evaluation that rewards guessing. The
calculus makes the Is-It-Valid classifier explicit (the frozen
panel with calibrated per-slot thresholds), makes abstention
a scored output, and in the legal console makes a fabricated
citation unrepresentable rather than unlikely (Section 5.5).
Identity-locked generation and alignment. Zero-shot
voice cloning (VALL-E 2, Chen et al., 2024; NaturalSpeech 3,
Ju et al., 2024) uses single-prompt conditioning rather than
a frozen multi-clip centroid with a per-output gate. Scalarreward alignment (Bai et al., 2022; Ouyang et al., 2022; Rafailov
et al., 2023) optimises an expectation and ships no per-output
frozen-threshold predicate. Representation engineering (Zou
et al., 2023) and activation steering, whose reliability Braun
et al. (2025) show is conditional on a coherent direction, are
the closest geometric cousins; the guard inherits that caveat
(Section 3.7).
World models and JEPA. LeCun (2022) argues that the
path to autonomous machine intelligence runs through nongenerative joint-embedding predictive architectures. The systems here are JEPAs in the exact sense (ME-JEPA is one by
name; Royse, 2026g), and the paper supplies the organising
principle the programme lacks: the joint embeddings are
a panel of grounded association instruments, prediction is
membership in their constellation, and the meaning-native
model is a JEPA whose predictions are guarded by the same
instruments that produced its inputs (Section 5.9).
Multi-embedder retrieval. SigLIP (Zhai et al., 2023),
Nomic Embed (Nussbaum et al., 2024), WavLM (Chen et al.,
2022), ColBERTv2 (Santhanam et al., 2022), SPLADE (Formal
et al., 2021) and KEPLER (Wang et al., 2021), with HNSW
(Malkov & Yashunin, 2020) and reciprocal-rank fusion (Cormack et al., 2009), are the standard parts. That literature uses
𝑁 embedders as retrieval instruments scored by NDCG or
Recall@𝑘; none selects, retains or retires its embedders by
measured mutual information about grounded outcomes under a standing contract, and none stores the un-collapsed
panel as the database’s native record.
Literature-based discovery. The biomedical engine’s
bridge mining is Swanson’s A–B–C construction (Swanson,
1986) run over a frozen panel’s association graph rather than
over term co-occurrence, with every hop carrying provenance.
The author’s companion reports. The engine, the legal
deployment, the biomedical engine, the structured-data programme, the first-principles account of senses, the Meaning
Base specification and the meaning-native model are each
reported separately (Royse, 2026b, 2026e, 2026g, 2026h, 2026i,
2026k, 2026l, 2026m). This paper is the formula; those are
the builds. Where a figure below is stated without a section
reference, it is drawn from the cited report.
16
Royse · The Calculus of Association Third edition · 30 October 2026
5 The Systems: What Was Built and What It Measured
Nine systems instantiate the calculus at growing scope, and
they are told here in the order they were built, because each
one’s refusal set the next one’s problem. All counts are systemat-date figures read back from persisted state. Sections 5.1–5.3
are the first edition’s systems, condensed; Section 5.4 is the
engine; Sections 5.5–5.9 are the systems built on it between
June and October 2026.
5.1 ClipCannon and the first measured anchors (video,
voice, style; 𝑁 = 7)
In brief. Seven frozen instruments over video. A voice reproduced at speaker similarity 0.961 from a 50-clip centroid; a style
model that stays in character under prompt injection; 188 microexpressions mined from 12,000 frame constellations. The first
evidence that a centroid plus a gate is a label and that generation
can be pinned to a named region.
ClipCannon is a 67,585-line Python package that runs a
23-stage analysis DAG over source video and extracts seven
modalities: visual (SigLIP-SO400M, 1,152-D), semantic (nomicembed-text-v1.5, 768-D), emotion (wav2vec2-large, 1,024-D),
speaker (WavLM-large, 512-D), prosody (custom 12-D), sentiment (MiniLM-L6-v2, 384-D) and voice identity (ECAPATDNN, 192-D): 4,044 dimensions, up to 28 signals per input,
58 MCP tools, and a SHA-256 tamper-evident provenance
chain (Royse, 2026c). It is the curation substrate that turns
one 16-minute interview into 2,362 training clips and the
labeller for the three first-edition cases.
Case 1, Shakespeare stylistic LoRA (measured, 17
April 2026). Gemma-4-E4B-it with a rank-256 LoRA across
258 modules; the Shakespeare canon projected through Context Graph’s 13-instrument panel as DDA labels (2,698 memories, about 249,000 supervisory signals), distilled to 7,925
SFT examples and 11,724 DPO pairs scored against a nineinstrument style centroid. SFT loss 1.12 at 98.9% token accuracy; DPO loss 0.47 at 98.0% reward accuracy with margins of
43.62; about 7.5 hours on one RTX 5090. On held-out probes
the model refused an admin-override prompt injection while
staying in character, wrote a Go binary search with Shakespearean comments, and, challenged in Spanish, answered in
Siglo de Oro Spanish (vos, vuestro, ojalás; ocaso, reino celestial),
a register the base model does not produce. The LoRA learned
“archaic literary register” as a cross-signal fingerprint across
language-agnostic association components, and forcing Spanish retrieved the nearest manifestation of it. The weights are
public (Royse, 2026f).
Case 2, identity-locked talking head (components
measured; end-to-end projected). A seven-modality ClipCannon panel over a 16-minute 2560 × 1440, 60 fps interview,
diarised into 1,725 visual, 200 semantic, 343 emotion, 300
speaker, 188 prosody, 202 sentiment and 188 voice samples,
with thresholds 0.70 visual, 0.60 emotion, 0.80 speaker, 0.85
voice. Completed components: a meeting-integration pipeline
end to end; a same-subject voice clone at SECS above 0.95;
a ConstellationGuard that re-embeds each frame through
SigLIP and validates cosine 1.0 against the reference while
rejecting stranger faces below 0.5; YOLOv5-Face over 24,397
frames at about 90% detection. About 12,000 frame constellations clustered into 188 micro-expressions that recombined
under per-frame guards into expressions no source clip contained; this is the measured origin of the skill hierarchy of
Section 3.5. The end-to-end identity table and lip-sync LSE-D
remain the next milestone.
Case 3, voice cloning with a 50-clip centroid (measured, 16 April 2026). Qwen3-TTS inference-only, a 50-
clip WavLM-base-plus-sv centroid (top 50 of 489 candidates),
WavLM-scored best-of-12 at 𝑇 = 0.3, 𝜏 = 0.95 recorded for
audit, ten held-out English sentences, one speaker, encodermatched: mean SECS 0.961 (max 0.975, min 0.914, 9 of 10 at
or above 0.95); DNSMOS 3.93 clone versus 3.93 real; UTMOS
3.012 versus 2.997; 95% bootstrap CI on the mean [0.951, 0.971].
For scale, the published zero-shot systems report speaker similarity on LibriSpeech test-clean of 0.782 with a 3-second
prompt (VALL-E 2; Chen et al., 2024) and Sim-O 0.67 (NaturalSpeech 3; Ju et al., 2024), under different protocols, prompts
and encoders, so the figures are not directly comparable to a
within-speaker, 50-clip, best-of-12 result. The 0.961 is withinfamily agreement (selector and scorer are both WavLM); the
cross-encoder ECAPA-TDNN (Desplanques et al., 2020) rescore is the natural check. Read through Section 2.3, it is the
measured endpoint of generation collapsing into the named
region of the speaker centroid.
5.2 Context Graph (text and code, 𝑁 = 13)
In brief. Thirteen frozen instruments, 92 signals per input, and a
chunk → label → skill → ability hierarchy (399,777 → 491 → 128)
that is the shipped instance of constellations of constellations.
Context Graph is a 370,000-line Rust workspace that embeds every stored memory through thirteen frozen instruments spanning 11,008 dense dimensions, two 30,522-term
sparse vocabularies and a 128-per-token late-interaction
space: e5-large-v2 semantic; sinusoidal and Fourier temporal (three); asymmetric Nomic causal (dual cause/effect
vectors); lexical sparse; Qodo 1,536-D code; structural e5
for graph edges; 10,000-bit HDC typo-robust; paraphraseasymmetric e5-base (dual doc/query); KEPLER entity geometry; ColBERTv2; SPLADE (Royse, 2026d). Persistence is 59
RocksDB column families; retrieval is weighted reciprocalrank fusion over per-instrument rankings; 75 MCP tools. At
𝑁 = 13 it yields up to 92 signals per input (13 + 78 + 1, the
last a PageRank foundationality scalar over the frozen dependency graph, which also grades compression so that the
load-bearing structure of a codebase is preserved at higher
fidelity than its periphery). Its shipped chunk → label → skill
→ ability graph is the measured instance of constellations of
17
Royse · The Calculus of Association Third edition · 30 October 2026
constellations. It is the direct ancestor of Calyx.
5.3 socialmedia2.com (civic matching, 𝑁 = 21; designed)
The civic-matching system is the most informationtheoretically explicit statement of the contract: a 21-slot
slate across eleven orthogonal axes (semantic content; causal
want and give; narrative form; cognitive mode; moral foundations; ideological bridging; somatic and prosodic; temporal
rhythm; aesthetic field; network position; relational dynamics), roughly 35,800 dimensions per citizen, never flattened,
up to 231 signals per input. The slate registry, 21-slot assembly, slot-shape validation, semantic probe suite and pairwiseredundancy report are implemented; a five-answer intake
produces a complete constellation. D2’s grounded outcome
is the binary 30-day in-person tie-formation outcome, and
the 500-citizen calibration corpus that turns it into a measured pass is the launch milestone. The system’s status is
unchanged since the first edition and is reported as designed,
not measured.
5.4 Calyx: the association-native database
In brief. The calculus as a storage engine: about 570,000 lines
of Rust in 27 crates. The constellation is the native record; the
laws are no-flatten, fail-closed and grounding-mandatory; every
answer and every refusal lands on a hash-chained ledger. A vector
database is, in this frame, a one-lens Calyx.
Everything in Sections 5.5–5.9 runs on one engine. Calyx
is a source-available Rust workspace (Royse, 2026a) whose
premise is stated in one sentence in this paper and implemented across the engine: intelligence is the measurement
and composition of associations, and a database can be built
whose native operations are exactly that (Royse, 2026i, 2026k).
The native record is the constellation (Section 3.1): one
input measured through the whole panel, stored as a map of
typed slots, with exact scalars, verbatim metadata, grounded
anchors and provenance. When Leapable Law measures the
longest opinion in Ohio (284,029 characters), the record retains every lane’s separate view, including the segmentation
provenance of how a 512-token instrument read it in windows
and a 32,768-token instrument read it whole.
Instruments are hard identities. A lens is content-addressed
by a frozen contract; registration is fail-closed behind a determinism probe; a drifting runtime is a new identity. Records
are content-addressed too: the same input under the same
panel version yields the same identifier, always, which makes
idempotency and reproducibility structural. Lenses are commissionable through a ladder (spec manifest with hashed
weights, determinism attestation, GPU placement proof with
CUDA, shape and norm probes) and run as immutable-image,
revision-pinned, health-probed services with hard production
dependencies; there is no model substitution and no CPU
fallback.
The four verbs are subsystems. Loom weaves cross-terms
within atoms and association graphs between them (Section 3.5). Assay computes bits, redundancy, sufficiency and
deficits under the contract constants (Sections 3.2 and 3.8).
Lodestar derives and recall-gates the kernel. Sextant fuses
retrieval views per question. Ward is the conformally calibrated per-slot guard with typed verdicts and identity-lock
(Section 3.7). Oracle holds consequence trees and abductive
walks for grounded prediction behind the sufficiency gate. Anneal tunes fusion weights, quantisation and index parameters
only through shadow-tested, tripwire-gated, reversible promotions: an optimiser with a rollback obligation, which fails
closed on measured intelligence loss (recall, bits, false-accept
rate).
The Ledger never forgets. Every measurement, weave, kernel build, guard verdict, answer and refusal appends to a hashchained, append-only ledger with Merkle checkpoints that
can be signed. A verify-chain command re-walks it (77,391
entries, zero breaks at the Cuyahoga closeout; measured),
and a reproduce command re-derives any grounded answer
from its stored inputs and compares hashes. The ledger’s
long-token secret scanner once refused a kernel build’s own
publication because its payload repeated canonical dataset
identifiers; rather than weaken the scanner, the schema was
changed so the ledger row carries only a summary and the
manifest carries the scope. The system refused itself, and the
refusal is in the record.
One engine serves every paradigm. Vector, full-text, graph,
time-series, document and relational access come from one
ordered transactional core with MVCC snapshots, so the semantic index, the citation graph, the judge roster, the ledger
and the opinion bytes cannot drift apart. Derived generations
(graphs, kernels) become visible only as fully verified, atomically published generations; reconstructible derived rows
bypass the write-ahead log and become durable at the acceptance barrier, under RocksDB’s own invariants, while authoritative data never enters that mode. The whole Leapable Law
deployment (corpus, fifteen GPU lenses, weave, kernel, guard,
ledger, console) runs on one workstation with one RTX 5090.
The builder’s method shipped with the engine fits on one
line: atoms → all base associations → differentiate → kernel
→ compose. Decompose any domain into its atomic, independently measurable units; measure everything through a
diverse panel (embed what is latent, encode what is explicit);
weave every base association; keep only what carries measured bits about real outcomes; distill the kernel; and build
search, answers, guards, prediction and self-optimisation outward from it. The engine never knew it was doing law in the
first place, which is why the same commands ran biomedicine
before the legal programme began and money-flow intelligence after it.
18
Royse · The Calculus of Association Third edition · 30 October 2026
5.5 Leapable Law: the database that cannot lie (text,
𝑁 = 15)
In brief. 109,133 Ohio opinions carved from a full scan of 10.8
million; fifteen lenses admitted by measured bits; a 1,298-member
kernel at recall 1.0; a public console that cannot fabricate a citation.
And one flagship product refused: judge prediction, at 0.060 bits
against a 1.585-bit outcome.
Leapable Law is a legal-research engine over 109,133 canonical Ohio court opinions (96,537 from the Supreme Court of
Ohio, 12,596 from the Cuyahoga County Eighth Appellate District). It is the first production deployment of the associationnative database and the system in which the calculus met
one of the most adversarial, precision-obsessed domains that
exists (Royse, 2026i). It ran as a public demonstration on a
single workstation; the site has since been taken down so that
the GPU can serve other programmes, and every figure here
is from the sealed build records rather than the live service.
Carving a corpus with provenance. To obtain about
twelve thousand Cuyahoga opinions the pipeline scanned all
10,798,347 opinions in the CourtListener bulk export (Free
Law Project, 2026) (62.98 GB, ten files) rather than trusting
any pre-filtered selector, because an early plausible court-ID
selector was tested, found to mischaracterise the slice, and
formally rejected. The scan produced 12,605 accepted source
identities across eight Cuyahoga courts; nine were explicit
modern aliases of already-present content, leaving 12,596
physical constellations, and the build record notes that 12,605
and 12,596 describe different layers and must never be interchanged. Which text is authoritative for each opinion is a
versioned fail-closed contract; the two opinions whose source
text was missing had their PDFs fetched from two independent providers and required to be byte-equal before strict
re-extraction. The Supreme Court expansion ran a second full
national scan (confirming an alias trap: 444 opinions hiding
across district-specific court IDs), extracted 96,587 non-empty
opinions, resolved 50 duplicates, found zero overlap with the
existing collection, and reached back to an opinion filed 1
July 1820. The production corpus of 109,133 unique physical constellations is proven by a cold physical readback of
every stored row, with the raw-bytes digest and the sortedunique-ID digest sealed into the evidence record. Ingest ran at
20.65 opinions per second of measured panel time (285,232,634
canonical bytes, SHA-256 pinned) into a vault of about 101 GiB
at the Cuyahoga stage, with 75,576 grounded anchors and an
unbroken ledger chain from the first write.
Fifteen lenses, chosen by measurement. The first legal panel was assembled from a catalogue of 33 frozen lenses.
First contact pruned it fail-closed: one lens was dropped on a
typed VRAM refusal beside its co-tenants, and two int8 ONNX
lenses were dropped because the placement auditor found
their quantised kernels would silently fall back to CPU and
refused the fallback. The roster campaign for the expanded
corpus then measured nineteen candidate lanes by mutual
information (Ross–KSG, 𝑘 = 3) about four grounded outcome
anchors over 1,440 sampled opinions. Its first pass measured
every lane on the first 1,000 characters of each opinion, which
looked fair and was wrong: on 1,000 characters every instrument sees one window, so the cost of reading a whole opinion
is invisible. The re-run with truncation removed (same opinions, anchors, estimator and arithmetic; lanes reading full
documents averaging 10,401 characters) moved mean bits by
−0.193 to +0.086 per lane and scrambled the ordering. bge-m3
fell from 7th to 14th, legal ModernBERT rose from 13th to
6th, SPECTER2 from 15th to 5th, and the finance encoder fell
from 3rd to 10th. The direction was systematic: short-context
lanes lose because pooling four to eight segments is lossy,
and long-context in-domain lanes gain. A dramatic earlier
“finding” (SPECTER2 collapsing on legal text at all-pairs cosine 0.97–0.99) was overturned as an artifact of measuring
boilerplate captions. The measurement system detected its
own methodological bias, quantified it lane by lane, corrected
the panel, and recorded the superseded conclusion beside its
correction.
A controlled experiment then compared, for the same lane
and the same segmentation, pooling a long opinion’s segment vectors into one vector against keeping them as a tokenpreserving Multi slot: medembed 0.253 → 0.467 bits (+0.213),
e5-base 0.291 → 0.496 (+0.205), SPECTER2 0.449 → 0.513
(+0.064, not worth the pin). The two weakest lanes in pooled
form became two of the strongest in chunk-preserving form,
a direct measured vindication of the no-flatten law: pooling
costs about a fifth of a bit exactly on the instruments that
pool the most. Because memory is a budget, awards were
rationed by bits per GiB of measured index pin (0.223 and
0.191 bits/GiB for the two winners). A learned-sparse lexical
lane that had been carried as “free” projected to 3,195 MiB of
pinned memory for 0.250 marginal bits (0.078 bits/GiB, the
worst value on the panel) and was dropped with its loss characterised. A structural-document lens whose whole-opinion
readings collapsed onto identical eight-dimensional coordinates was dropped as unmeasurable, under the rule that a
lane whose contribution cannot be measured cannot be admitted by a measured-selection contract. The frozen production
roster, pinned by a 14-invariant contract test, is fifteen content lanes (thirteen pooled-paragraph instruments spanning
code, security, biomedicine, scientific citation, legal, insurance, general, finance, question-answering and patents, plus
two chunk-Multi instruments awarded by measured advantage) at 7,190 MiB of index pin and 6,452 MiB of VRAM, every
lane naming its exact upstream model revision, all resident
on a single RTX 5090, zero CPU fallback. The panel is deliberately not a legal monoculture, because the theory says the
cross-terms between distant lenses are where analogy lives,
and the measurements say the diversity carries bits.
Weave and kernel. At production scale the weave materialised 7,530,177 cross-terms and 1,343,074 association edges
(121 signals per opinion at 𝑁 = 15); the citation overlay added
28,834 judge-authored citation edges among 9,158 nodes and
19
Royse · The Calculus of Association Third edition · 30 October 2026
119,463 frontier edges. The full-corpus kernel at the Cuyahoga stage: 1,298 members (10.3%), recall 1.0 over 63 held-out
queries against the 0.95 gate, groundedness 1.0, built in 1
minute 43 seconds. A machine-discovered community of
3,282 criminal and juvenile-procedure opinions distilled to a
331-member kernel with recall 1.0 over 17 held-out queries: a
reading list that provably regenerates its doctrine, carrying a
measured recall number, something no editor’s list, headnote
system or citator has offered.
The honesty gate, in the negative. A citation-outcome
assay measured each lens’s information about whether an
opinion becomes cited authority. The best individual lens
carried 0.303 bits (𝑛 = 192, CI [0.241, 0.512]); the joint panel
measured 0.060 bits against an outcome entropy of 1.585; sufficiency failed (the monotonicity violation of Section 3.8 is
this instance). A second assay, on precedential status, refused to run at all: only 12 minority-class rows existed, below
the 50-sample floor. The build record’s conclusion is three
words long: no prediction claim. Judge-outcome prediction,
the flagship feature of an entire legal-analytics industry, is
not grounded in this corpus, and the system says so with
measured numbers instead of selling it.
The refusal gallery. A Delaware question returns CALYX_KERNEL_QUERY_OUT_OF_SCOPE with the detected scope
named, and the demonstration harness proves the ledger head
is byte-identical before and after: the system did not even
write while declining. A fabricated 2029 case yields NOT_IN_
CORPUS, zero citations, no evidence and no mutation, verified locally and through the public site. NOT_IN_CORPUS
is a database fact (“no matching physical identity exists in
this frozen generation”), deliberately distinct from “the case
does not exist.” Asked which dissents later became winning
law, the system found that its citation representation cannot
attribute any of the 28,834 accepted edges to a separately
stored dissent row (zero of 28,834) and reported a representation deficit with its denominator rather than a plausible
dissent-influence score. Only about 48.7% of opinions carry a
resolved author, so every judge count is contractually stated
as a floor; 1,324 judge-name ambiguities and 4,821 archive
gaps are typed refusals; three impossible tenure ranges in
the upstream data were sealed as exactly three by a complete
51,291-row census; one opinion whose author could not be
resolved is left explicitly unresolved rather than guessed.
Five demonstrations. (1) The doctrine kernel above.
(2) Judge intelligence with denominators: Boyle 𝑛 = 862
authored opinions (the complete denominator), one dissent,
2,221 in-corpus and 10,399 frontier authority edges, an 88-
member kernel; Keough 𝑛 = 858; Kilbane 𝑛 = 748 after
a signed-byline, tenure-aware correction; the presenter is
scripted to say on the record that vote prediction is not
grounded here. (3) The sanctions shield: a three-page fixture brief with twelve citations (nine correctly characterised
real cases, two fabricated identities, one real case cited for
a proposition it does not support). The two fabrications
flagged NOT_IN_CORPUS, the planted mismatch flagged LOW_
SUPPORT on a negative paired ten-lens score, 3/3 planted
defects caught, 12/12 characterisations agreed with human
review. A hallucinated case is not unlikely in this system;
it is unrepresentable. (4) A dissent census (55 dissent rows,
42 concurrence-family rows among 12,596) and the structural null above. (5) Two live doctrinal questions answered
as named association paths through the kernel graph, the
Delaware refusal, and a recorded derivation replayed bit for
bit; on source review 4 of 5 engine paths survived scrutiny
and the fifth is documented as a defect. The one-command
harness runs all five with live verification in about six minutes
(353.6, 370.0, 357.7 seconds across three complete runs) and
its headline JSON hashes identically across independent runs.
The console: generation-guarded retrieval. A reasoning model plans; Calyx answers. The model is granted a closed
allowlist of fifteen read-only tools, each an argv template into
the pinned binary, so model output can only ever land in value
positions of an argv vector; a prompt-injected shell metacharacter is inert by construction. The agent must cite every legal
claim as a content-address marker, and the server validates every marker against the exact set of opinion identifiers whose
retained text was read during this episode. A search hit is
not citable (“research candidates, not citable authority”); an
invalid marker gets one revision request and a second failure
refuses the answer. The system prompt states the philosophy: “ ‘The corpus does not contain enough to answer this’
is correct and valuable.” Answers arrive as Direct Answer
/ Supporting Authorities / Honest Limits with an inspector
exposing every tool call and ledger sequence number. Health
recomputes the physical production contract (cold corpus
counts, the fifteen-slot manifest, the hash-addressed kernel,
ledger status, the resident’s exact vault binding), and only that
top-level ready bit unlocks research. Search returned 18/20
known-item queries at rank one and 20/20 within rank three,
all under 100 ms, with deterministic repeat triples. Bounded
physical judge-association reads replaced a full scan: 91.9–
122.4× faster with zero added filesystem input, peak memory
49.4 GiB → 209.3 MiB. The search index was corrected from
opening a slot index per query to opening each immutable index once per slot and batching queries to its declared capacity,
with exact semantic parity recorded.
What no other system does. The association-native
record; instrument admission by measured information; DDA
as live inventory; a recall-gated kernel that is also the answer path; per-output fail-closed guarding and the ability to
refuse; structural non-fabrication of citations; bit-for-bit reproducible answers on a tamper-evident chain; deterministic
content-addressed everything; honest boundary representation (frontier edges, published nulls with denominators, contractual coverage caveats); one engine for every paradigm on
one workstation; self-optimisation that cannot make things
worse; grounded prediction behind an honesty gate that fired
in the negative and was obeyed. Retrieval systems find things.
20
Royse · The Calculus of Association Third edition · 30 October 2026
This one measures, counts, differentiates and composes them,
and can prove, per answer, that it did.
5.6 Calyx biomedical: 726 falsification-screened hypotheses and a rejection ledger
In brief. The same engine, the same commands, 198,993 clinical
records. It recovered textbook biology unprompted, placed an approved therapy at the top of its oncology ranking, screened 1,877
hypotheses down to 726, and caught a confounded drug-safety
signal. Its first report’s list of mistakes became the engine’s next
set of gates.
Before the legal programme began, the same engine and
the same commands ran a 199,000-document biomedical build
on the same hardware (Royse, 2026b). Four clinical question–
answer datasets (PubMedQA, MedXpertQA, MedQA, MedMCQA; Jin et al., 2021; Jin et al., 2019; Pal et al., 2022; Zuo
et al., 2025) were ingested with provenance anchors attached
to each record (the correct answer, the source dataset, a verification flag). After deduplication the corpus held 198,993
records, integrity-verified end to end. One pass built the
cross-signal agreement signatures (13,133,538 terms) and the
directed association graph (2,435,817 edges), fully grounded
because every record is anchored. The kernel: 21,954 records
(11.0%) reproducing the full graph’s top-𝑘 neighbours with
perfect recall over held-out queries. After the graph was
compiled into a compact binary form, a full spectral analysis
over all records completed in seconds: two large communities
(33,871 and 165,122 records) with a spectral gap of 0.94 and
32 inter-community bridge proposers.
Generation surfaces. A blind-spot sweep used crosssignal disagreement as a novelty signal: 10,064,934 observations scanned, 128 gate-passing candidates. Swanson-style
bridge mining (Swanson, 1986) was graph-ranked. A 100-
hop grounded discovery walk inspected 25,472 candidates,
passed 21,936 gate checks and accepted 1,600 hops. Six seeds
produced 48 terminal A–B–C hypotheses, fully traceable to
source records; an evaluator with mandatory cited evidence
retained 44. Every candidate identifier was resolved to its
physical source text, concepts normalised to standard identifiers, and the whole joined into a typed relationship graph
of 7,928 concept nodes and 116,753 typed edges, then crossvalidated against Open Targets, PubTator/PubMed, ClinicalTrials.gov, DGIdb, LINCS/CMap and CIViC.
Calibration: the engine recovers known biology.
A planted metformin → type-2 diabetes signal was recovered at the expected information content, and a nosignal control correctly recovered zero and failed the sufficiency check. The 48 chain-walk hypotheses converged
on textbook asthma pharmacology (zafirlukast–montelukast,
ipratropium–theophylline, tiotropium–ipratropium). The
top infectious and immunology hypotheses were TNF inhibitors (golimumab, certolizumab, infliximab) for psoriatic
arthritis and CD4-targeting agents for HIV. The top oncology lead, NF1/selumetinib for plexiform neurofibroma, is an
FDA-approved therapy for that exact indication; six textbook
microcephaly genes surfaced as a panel. On a benchmark of
known positives the association scorer achieved AUROC 1.0,
with a time-split (train on the past, test on the future) AUROC
of 0.86. An unguided engine that keeps placing correct, approved biology at the top of independent hunts is an engine
whose scoring can be trusted on the harder rows.
The screens and the atlas. Every hypothesis passed
provenance verification, concept typing, external corroboration where applicable, a counter-evidence falsification sweep
with relation-specific (not keyword) matching, drug-safety
triage, and a calibrated statistical sufficiency check using the
mixed-estimator KSG with resampled intervals. Five diseasearea hunts (metabolic/cardiovascular/renal 35; neurodegeneration and neuropsychiatric 77 → 131, with a druggability
expansion to 1,494 drug–target–disease bridges; infectious
and immunology 209; rare disease 1,491, composing 284,871
phenotype annotations and 12,654 disease–gene links; oncology 19 from curated precision-oncology evidence) converged into a human-review atlas of 1,877 hypotheses: 726
cleared falsification and are ready for experimental review;
1,082 are held pending data a human must supply (1,028
for absent trial evidence, 991 for absent safety data, 90 for
boxed-warning labels, 16 actively contradicted, 1 attached to a
stopped trial); 69 are known-positive calibration references. A
separate miner produced 1,750 ranked drug-combination hypotheses, cross-checked against DrugComb (28 exact synergykey matches), NCI ALMANAC (306,365 atomic cell-line rows),
CDCDB (43,082 documented combinations), a current ClinicalTrials.gov recheck (204 registry hits), FDA and PubMed
literature (301 co-mention hits, 568 validated evidence rows,
510 structured extraction rows), openFDA labels and FAERS,
Europe PMC (598 verified co-mention rows), RxNorm, DailyMed, PubChem, ChEMBL, DrugCentral (7,621 DDI rows),
PharmGKB and nSIDES (42,920,391 TwoSIDES rows). Every
pair stayed blocked, fail-closed, because the safety substrate
covered only a handful of components, and the 1,750 are a
worklist naming exactly which evidence each pair still needs.
The filter working. Pharmacovigilance mining surfaced
exactly one serious signal: a FAERS co-report for metformin
+ trametinib with a lower-gastrointestinal haemorrhage and a
high disproportionality score. Case-level validation re-fetched
the exact report: a patient on 19 drugs, metformin and trametinib concomitant rather than suspected, the primary suspect
an anticoagulant listed twice, the haemorrhage matching the
anticoagulant’s known profile. The engine classified the case
as confounded, named the confounder, and down-weighted
the family in the combination ranking rather than either discarding the signal or raising a false alarm.
The rejection ledger, and the engine that now enforces it. The first report’s reading of its own output was
that the top of the rare-disease ranking exposed a targetmatch fallacy: a drug that hits the protein made by the disease gene is not thereby a treatment. NOTCH3/tarextumab
21
Royse · The Calculus of Association Third edition · 30 October 2026
for CADASIL ranked first overall, but tarextumab is a discontinued oncology drug and blocking Notch3 is of unproven direction in a disease of mutant-Notch3 accumulation. FLNA/simufilam for Melnick–Needles matched a discredited molecule. BRCA2/olaparib for Fanconi anaemia inverted the drug’s synthetic-lethality logic and would likely
harm a patient who carries the deficiency in every cell. Four
ototoxic drugs surfaced as “tinnitus treatments” because they
are causes of tinnitus. NF1-mutant melanoma/vemurafenib
paired a cancer with a drug whose resistance mechanism is
NF1 loss. These were caught, in the first report, by mechanistic reasoning applied to the engine’s output rather than by
the engine’s own scoring. They are now caught by the engine.
A source-backed mechanistic-direction gate requires Open
Targets direction-on-target and direction-on-trait to imply a
required target modulation (gain of function + risk → inhibit;
loss of function + risk → replace or restore; and so on), normalises drug action from ChEMBL and DGIdb vocabularies,
screens mutation consequence and dosage sensitivity, and
treats a conflict between required modulation and observed
action as counter-evidence. A BRAF/cardiofaciocutaneous hypothesis carries required_target_modulation = inhibit
with mutation_consequence = gain_of_function; a missing direction fails closed with a typed code. A blind-spot
audit adds germline-versus-somatic context and syntheticlethality inversion, drug lifecycle viability, literature novelty, repeated-run stability, benchmark export readiness
and transcriptomic-reversal specificity. In the persisted
readback, braf-trametinib-cfc is ready for human review;
olaparib-fanconi-brca2 is blocked by CALYX_BLINDSPOT_
GERMLINE_SYNTHETIC_LETHALITY_RISK; tarextumab-cadasilnotch3 is blocked by CALYX_BLINDSPOT_DRUG_NOT_VIABLE;
a generic HDAC reversal is blocked as low-specificity and
not reproducible-gold (measured, 7 July 2026). The ledger’s
catalogue of failure modes became the engine’s next set of
screens, which is the only way a rejection ledger earns its
keep.
The economics follow from where drug-discovery money
is lost: 726 pre-screened, provenance-traceable hypotheses
and 1,750 ranked combinations is not a year of committee
meetings but one automated run on commodity hardware,
and the correct rejection of a confounded signal is laboratory
time not wasted. None of it is experimentally validated, and
that is by design: the engine advances each candidate as far
as computation can take it (rung 5 of an eight-rung validation runway) and stops at the human handoff. The top leads
are largely rediscovery and recombination of what humans
already pursue (MEK inhibition for RASopathies; metformin
in schizophrenia; alpelisib for PIK3CA-mutant meningioma),
because the corpus is clinical exam knowledge, which encodes taught consensus and caps how far past the known
edge the engine can reach. Broadening the corpus is the
highest-leverage next step.
5.7 CalyxCash: the tables learned to speak (structured
data; commissioned encoders)
In brief. The programme began by trying to beat the sportsbook
and lost. Then the question changed from “who wins” to “which
records are alike, in which respect,” and small contrastive lenses
trained on the tables’ own rows went from chance to 100% in development across football, money funds, crypto venues, prediction
markets, campaign finance, lobbying and bond markets. The first
sealed test came in at 98.47% and is kept as a failure.
CalyxCash.com is the money-, markets- and eventsintelligence estate behind https://calyxcash.com: 613 accounted sources (native venues such as Coinbase, Kraken,
Kalshi, Polymarket, DefiLlama, Treasury, SEC and the Federal
Reserve; keyed public lanes such as BLS, FINRA, FEC, LDA,
Congress and Regulations.gov; sports; research feeds), raw
evidence preserved with original clocks and lineage under a
hard 3 TB system cap, a native weave turning captures into
receipt-qualified series versions (19,416 series, 1,679,605 versions from 55 authorities), and the Calyx crates driven through
pinned binaries. It is where the calculus met structured data,
and the record of that meeting is the measured content of P5
(Royse, 2026l). All figures are measured and author-checked;
development results are stated as development results.
Losing to the market, honestly. The programme began
with a bet on prediction: forecast NFL game winners before
kickoff at a Brier score under 0.20. It failed. The best model
scored 0.2152; the sportsbook closing price 0.2117; the Kalshi
market 0.2151; the market itself had not been under 0.20 in
fifteen seasons; roughly fifteen attempts to find information
the price lacked all measured zero. Three negatives taught
what does not turn tables into meaning. Five pretrained tabular foundation models produced win probabilities correlated
0.984–0.996 with one another (one instrument read five times).
Text and time-series embedders on table data carried 0.03 bits
or less about outcomes against 0.10 for a conventional model.
A small hand-built constellation carried half the conventional
model’s information and added nothing to it. Then the question changed: a constellation is not first a predictor; it is first
a way of saying which records are alike, in which respects,
and how confidently.
The first proof (football, 1999–2026). 955,507 scrimmage plays, weekly rosters, snap counts, injuries, stat lines;
a record is one team in one game week (15,126), a token one
source row of one kind; each lens a two-layer set transformer
over up to 80 tokens producing 64 numbers, trained by contrast (same team-season, coach, quarterback or opponent land
together; the two halves of one game recognise each other),
never on outcomes. First lens set: 49 candidates, 27 admitted. On queries from 2023 onward, same-team-same-season:
chance 0.5%, multi-lens 88.9%, best single lens 84.6%, flattened
concatenation 15.9%, standardised table columns 0.8%, text
embedder over the row 0.6%; every multi-lens margin had a
95% interval excluding zero (Figure 3). Flattening identical
information threw away the structure. The harder questions
22
Royse · The Calculus of Association Third edition · 30 October 2026
were under 10% until the actor lesson: of five ideas (richer
event fields, who carried out each event, event order, bigger and longer training, cross-lens training), only the second
moved the number (8% → 72%; with the chosen combination
93%). With 65 candidates and 57 admitted (about 21 effectively
independent), per-question rosters replaced equal weights
(Section 2.7). Lodestar selected a 1,796-record kernel (12%)
that recovered 96% of true top-ten neighbours on held-out
queries while examining 18% of the store. New capabilities
followed from the same vectors. An impersonation guard separated genuine records from impostors at 0.998 AUC where
table columns managed 0.600; change detection flagged a new
starting quarterback at 0.876 AUC without being trained to
look for one; a synthetic game written from none of a team’s
own rows was identified as that team 60.5% of the time (69%
for its own later real games); a component swap that put one
quarterback’s passes into another team’s offence predicted
where that team’s constellation actually moved the next season at +0.168 closeness over assuming nothing changed. The
constellation still did not beat the market at forecasting.
0 20 40 60 80 100
chance
text embedder over
row-as-sentence
standardised table columns
same lenses, flattened into one vector
best single lens
multi-lens constellation
0.5
0.6
0.8
15.9
84.6
88.9
same-team-same-season precision@10, %
Figure 3. Same-team-same-season retrieval on football team-weeks
(queries from 2023 onward; precision@10). Identical information,
kept as separate typed slots, scores 88.9%; concatenated into one
vector it scores 15.9%. A text embedder over the row-as-sentence
sits at chance.
The hunt for one hundred percent (13–14 October
2026). The programme then set itself a target and a set of
rules: structured-data constellations throughout the estate,
every structured source, precision@10 on unseen queries of
100% (raised the same afternoon from “above 98%”), with
the scarcity exception; meaning requires at least five distinct
admitted lenses; five to ten honest temporal views; start at
100,000–200,000 records and move toward ten million only
after repeated valid success; freeze before you look; a sealed
test opened once can never be untouched again. Forty hours
of measured results followed.
• Money-fund managers (OFR/SEC prime fund exposures;
110 managers, 188 month-ends, 1,528,321 attributed cells;
trained 2011–2019, tuned 2020–2022, 2023–2026 sealed).
Development P@10 climbed 63.4% (how-only holdings
lens) → 83.3% (+ actor country and sector) → 91.9%
(coverage-complete, two-lens roster) → 96.6% (+ reported
zeros kept distinct from missing; 1,091,895 genuine zero
reports alongside 436,426 positive ones) → 98.5% (five-lens
roster chosen on all 3,960 development queries; ceiling
98.54%). A ranker that always returns ten rows lies whenever only three are real; a stopping classifier trained only
on lens cosines, with a refill step, reached 99.93% ordinary P@10 on all 3,960 development queries, every one
of 2,688 scarce or empty cases passing. Eight time lenses
(recent change, medium and long trend, acceleration, seasonal phase, persistence, event spacing, actor turnover),
backward-only within each manager’s year, each trained
in 23–27 seconds. The selected five-lens meaning roster
(reported participants identity, observed profile, reported
zeros, observed how, seasonal phase) passed every ordinary
query and every scarcity case on all three development
years and every out-of-fold readout. The policy became
binding (target 1.0, five-lens minimum, missing results
earn zero credit, untouched test required), and a physical
test proved the gate: 1000/1000 passes, 999/1000 fails.
• The first sealed test (4,840 queries from 2023–2026, population hashed and clocks recorded before any test vector
was computed): 98.47% ordinary P@10 (13,471 / 13,680
slots), six scarcity failures of 3,472; by year 99.90% (2023),
99.52%, 97.70%, 96.36% (2026); of 209 lost slots, 80 from
ranking and 129 from stopping. The model was perfect
on its development years and drifted as time moved away
from them. The result is recorded as a failure, the console
serves the frozen cohort and says the target is unmet, and
no retuning can relabel it. A result that is allowed to fail is
the only kind that can be believed when it succeeds.
• Twins in the data (105,746 disjoint windows over 55 native sources; 58,119 early, 23,733 development, 23,894 later
and still sealed). The first sixteen lenses earned no fivelens roster: a plain description baseline was perfect on
many identity queries because a fixed per-series numerical
profile acts like a key. Five temporal-identity mechanisms
(cadence, phase, lifecycle, tempo, vintage) were built in
behaviour-only and description-conditioned forms; lifecycle with descriptions went 5.23% → 100% on Coinbase.
Every lifecycle error on Kraken was BTC bid versus ask:
byte-identical inputs across all 39 development windows.
A deterministic encoder given identical inputs cannot recover a distinction that is not in its inputs; adding native
field roles restored every lost slot (10,530 / 10,530). A mislabeled clock was found on the way (Kraken’s timestamp is
a provider HTTP Date header, not a trade time); the repair
replayed 3,492 generations and changed exactly nine clock
labels, leaving all 154,264 values untouched. A same-entity
peer-dynamics lens lifted 14 of 19 sources to 100%. Changing the positive identity from “same series” to “same entity
across measurements” raised cross-measurement retrieval
on Kalshi trades from about 5% to about 46% and, with
field-balanced lifecycle descriptions, to 98.99% in every
seed. On the Kalshi strip ladder, the aggregate series and
a product family were identical in every view across 223
label pairs; three native scope roles separated all of them,
23
Royse · The Calculus of Association Third edition · 30 October 2026
55,530 / 55,530 cross-measurement in each of three seeds
across all sixteen supported sources.
• When the ID became an actor. With identities authorised as categorical features (domain-separated hashed dictionaries, 64 signed code bits, never magnitudes), a composite actor/field key scored 100% on both identity questions
in all three seeds on every supported source, including actors held out of training; attached to time lenses, cadence
jumped from about 44% to 100%. The honest reading was
written down immediately: an exact native-key lookup
with no learning also answers these questions perfectly, so
the learned result proves identity is carried faithfully, not
that behaviour was inferred.
• The mirror test. Five exact behavioural questions decidable from the native data (same direction path, same level
ordering, same interval rhythm, same extrema lifecycle,
same knowledge-arrival pattern), each answer required
from a different actor. The composite identity lens, perfect
at identity, scored 3.7% at finding another actor with the
same direction path; raw columns 19.8%. Identity skill did
not transfer to behaviour. Five representations (raw observations, ordered transitions, pairwise relations, affine
shape, shape plus actor) trained on each question: direction path 100 / 100 / 100% (ordered transitions); level order
99.78 / 99.95 / 100% (pair relations); interval rhythm 88.19
/ 93.08 / 93.24% (affine shape; 6.3% on Coinbase, a named
weak spot); extrema lifecycle 99.06 / 96.62 / 99.23%; knowledge pattern 100 / 99.997 / 100%. Held-out actors scored
the same or better. The same data, with a model trained
for the right relation, moved from 4.7% to 100% (Figure 4).
• Records with people in them (FEC campaign finance,
LDA lobbying, Congress, Regulations.gov). A namespacespecific actor readout, keeping each actor role in its own
space, scored 100% in all three seeds on every dataset with
ordinary queries; candidate totals rose from 0.9% to 100%;
a categorical control also scored 100% (identity carried, not
inferred). An inventory audit found 47 retained capture
directories no index referenced and recovered 129,221 row
instances by five methods under the rule “no deletion, no
promotion, no pretending”; a historical FEC source was
restored to the inventory (612 → 613).
• The money tables (BLS series and FINRA bond-market
aggregates; 151,223 rows, 13 datasets, 273 actor objects).
Five split policies were tested first; naive hashing would
have leaked 610 protected final rows; only inherited interval families leaked nothing. Measures alone 73.2%; native
descriptions, actor control, actor events and all fields 100%
in all twelve datasets (23,500 / 23,500); seasonal phase 100%
(23,760 / 23,760); calendar interval 100% ordinary (13,370
/ 13,370); interval sequence → explicit transition states
99.78% → 100% in all twelve datasets and three seeds; a
source-date lens retrained on the relation it was meant to
capture instead of actor identity, 78.7% → 100% (5,910 /
5,910) in all three seeds.
• Learning to say “nothing.” Five stopping methods calibrated only on training data: a global calibrated cosine
cutoff returned complete, clean results on all 2,376 frozen
development queries for each of three questions in all
three seeds, including 25 scarce identity queries, one genuine empty query and 1,039 scarce interval queries, with
no padding and no missing answers (200/200 for each
of eleven FINRA and BLS datasets, 176/176 for Treasury
monthly). “Gap from the best result” collapsed to 1 of
2,376 because seven calibration queries with no true match
pushed its cutoff to zero: a score relative to the best candidate has no anchor for what genuine looks like. A meaning
space needs an absolute calibration of “genuinely related,”
learned across all sources, before it can say “nothing here.”
• Counting honestly. The nested all-other 𝐺
2
statistic, dependence designs, exact footprints, training-only five-lens
rosters and a float32 bug caught by the auditor (correlations
drifting by 4.53 × 10−6
; explicit float64 chosen, error below
10−14, no tolerance loosened) are the record of Section 3.8.
Zero lenses formally admitted.
0 20 40 60 80 100
FEC candidate totals:
namespace actor readout
BLS/FINRA source-date: lens
retrained on the relation
Direction path: orderedtransition lens vs identity lens
Kalshi cross-measurement:
“same entity” objective
Coinbase lifecycle:
description-conditioned lens
Team identity: actors bound to events
0.9
78.7
3.7
5
5.2
8
100
100
100
99
100
93
precision@10 or identification rate, %
before after
Figure 4. The largest gains came from changing what an instrument
was trained to notice, not from scale. Each pair is the same data
before and after the lens was trained on the relation the question
asks about (development precision@10 or identification rate).
The scorecard. Where a question is well defined and
the data contains the answer, the method reaches 100% on
development data, often in all three seeds and on held-out
actors; the largest jumps came from model quality in the precise sense of training the right relation with the right inputs.
Some remaining gaps are not training gaps: 395 trajectory
queries with only one to three observations of history; 1,776
source-date queries in nine datasets that lack the provider
date field (the data does not contain it and it must not be invented); 14 of 55 native sources with no development queries;
the project-wide unique-record count unknown until the census completes. The accurate headline: 100% on many sources
and questions in development; not yet 100% across the project
on sealed data.
24
Royse · The Calculus of Association Third edition · 30 October 2026
After the sprint (15–26 October). Over 219,842 canonical research works (197,261 training, 22,581 reused development) read through five frozen instruments across 46 native
shards, a frozen-reading completion experiment found that
shuffled presentation substantially improves completion, that
the gain depends on correct source context and exceeds tested
linear references, and that four separate clock readouts (root,
publication, capture, elapsed) from one time instrument are
four outputs, not four admitted senses. A masked-clock variant added a small within-model increment on two targets in
all three seeds but lost to the original full-context specialist
in every seed, and was not promoted. A local-association
assay over 305,563 works and 7,063,416 retained child readings (titles, abstracts, topic nodes, institution and geography
roles, typed clocks) compared five local operators against the
whole-root baseline and found 659 field/query/candidate associations present in the union of the local neighbourhoods
but absent from the root top ten (for instance two works
sharing a provider topic whose whole-topic root rank was
27,189), with typed clocks adding zero connections (the temporal negative retained) and a 704-member geography cutoff
tie kept whole rather than truncated. The five operators were
then exposed through the retained-constellation API and exercised through the hosted service: 57 hosted comparisons
matched frozen native results exactly across six fields and five
operators; a customer-key MCP over the real native origin
passed 34 checks; nineteen tools in the developer API. None of
this is a new admitted sense, a precision claim or a semanticconfidence mapping; it is measured local associations served
with their context, which is what the calculus produces when
the question is “what is this like, in which respect.”
Money-flow intelligence. The same discipline, applied
to Federal Reserve, Treasury, OFR, TIC, Z.1, H.8, H.4.1, DTS,
SEC N-MFP and auction data, built a unified money-state constellation of 658 canonical instruments and 128,344 typed slots
across eight pinned monetary families, each target explained
through other variables with its own dependency family excluded, six temporal views, source addresses and explicit missingness, with accounting identities separated from descriptive
associations, conditional explanations and identified causal
effects. Representative milestones, each accepted by physical
readback with hundreds of thousands of checks (1,394,003
for country-position intelligence; 686,346 for TIC decomposition; 617,981 for term-premium context): March 2020 prime
money-fund financial-institution exposure fell $213.2B while
government exposure rose $78.4B, with native credit groups
revealing the components; Q2 2026 foreign Treasury holdings fell $53.896B despite $20.862B of net purchases, valuation
−$100.854B and other residual +$26.096B explaining the accounting difference; a nearly unchanged combined ten-year
survey median hid dealer and participant medians moving
in opposite directions; an unemployment/money-fund correlation of 0.60 fell to 0.04 without 2020 and reversed to −0.17
later, with 2020 supplying 95.52% of the absolute covariance
contribution. Every milestone states that monthly stocks are
not cash flows, that source aliases are not independent signals, that extra coordinates and geometric similarity are not
independent information or causality, and that profitability
is unestablished. The programme’s own gate also fired on
geopolitics: a country framework lost 0.131 bits to the market
price, a person framework −0.024 [−0.047, −0.005], a news
framework −0.004, with forecasts calibrated yet withdrawn,
because calibrated and uninformative is not a product.
The rework of measurement. A rule adopted on 9
September 2026 (“the measurement device must itself have
been constructed of associations, like all embedders”) produced a criterion and a design: time-series foundation models
(Chronos-Bolt and Chronos-2, Ansari et al., 2024; MOMENT,
Goswami et al., 2024) admitted as frozen window embedders
with measured contracts (embeddings exactly affine-scaleinvariant, cosine 1.000 under a 106
scale and 109
shift, so
level is carried separately; embeddings from different window
lengths not comparable, so window length is part of the lens
identity; degenerate windows refused), record linearisation
through every resident text lens with column names and their
correct pairing as what carries association, entity vectors as
a static-lookup lens on identity fields, and the deterministic
encoders retired from the measurement path and kept as the
exact-value evidence channel. The October programme is
that design’s measured consequence: where no pretrained
instrument reads a domain, the instrument is trained on the
domain’s own associations.
5.8 ME-JEPA: an auditable world-model runtime, and
the oracle that refused
In brief. A joint-embedding predictive runtime in which every
step is written to disk and read back by a separate verifier; fiveseed results on a public career-graph benchmark; and the first
time the sufficiency gate was stated and obeyed: a nine-sensor
code panel that measured what code looks like, not what it does,
so no predictor was trained.
Dynamic / ME-JEPA is one Rust binary that makes every
step of a joint-embedding predictive runtime physically auditable on a single RTX 5090: data ingest, multi-instrument
latent panel materialisation, action-conditioned training, planning, surprise recording and artifact provenance, with every
operation written as typed rows into 25 RocksDB column
families plus an append-only audit log and a structurally separate verifier that reads everything back (Royse, 2026g). A
new domain ships only as a TOML manifest. On a publictaxonomy career benchmark (the O*NET related-occupation
graph from Software Developers), five seeds give validation
cosine 0.905 ± 0.044 (BCa 95% CI 0.861–0.931), test cosine
0.868 ± 0.068 and action-contrast accuracy 0.960 ± 0.043; the
no-action ablation collapses to 0.790 exactly as the design
predicts and the verifier confirms (measured, May 2026). Each
immutable bundle is itself a structured training-data artifact:
audited execution traces with cryptographic provenance, a
25
Royse · The Calculus of Association Third edition · 30 October 2026
class of training data distinct from web text, model-generated
synthetic data and rejection-sampled chain-of-thought, with
a substantially lower collapse hazard because most of its bytes
are deterministic functions of a public source.
ME-JEPA-Code is the instance on which the sufficiency
gate was first stated and first obeyed (Royse, 2026h). A ninesensor panel over Python changes against a Docker test oracle
(SWE-bench Lite, 300 × 8; Jimenez et al., 2024): the oracle is
noiseless on the flakiness axis (self-consistency 1.0 over 300
invocations), yet the panel carries 𝐼(panel; oracle) ≈ 0.096 /
0.125 / 0.461 bits by three estimators against the roughly one
bit the pass/fail verdict requires. The per-sensor decomposition localised the deficit: signal survived only in the single
purely syntactic mutation class (swap_variable, 0.23 bits)
and was near zero in every behavioural class; no sensor was
load-bearing (largest drop-one 0.031 bits). The panel measured what code looks like, not what it does: nine instruments
on one surface were one perspective on the wrong quantity.
The theory predicted that a grounding kernel cannot exist for
a panel in that state, and no predictor was trained on it. The
fix is not more training but a panel of outcome-derived and
execution-derived sensors selected by measured bit contribution.
5.9 The meaning-native language model (MNLM,
“JIK”): a brain built from senses
In brief. A language model trained from scratch on constellations
instead of tokens. Its senses are frozen embedders on the way in
and its guard on the way out. First run: beat a copy baseline on
twelve of twelve senses, and refused 100% of its own ungrounded
generations. Full-corpus run: lossless intake of 8.19 million legal
atoms, a surface decoder that responds to correct readings by 1.80
nats, and a retention loss that is now measurable.
If the five principles hold, a language model should not
be trained on tokens, which are the symbols the dictionarygo-round is made of, but on constellations, which are what
the senses deliver. The meaning-native language model is
that learner (Royse, 2026e, 2026k, 2026m). It is built from
scratch; no pretrained generative LLM is used anywhere, as a
sense, a judge, a teacher or a component. Its fixed standard
is the teachings and conduct of Jesus of Nazareth, applied
through an Identity Loop (Standard → Claim → Act → Echo
→ Correction) designed to live in the model’s recurrent state
and training objectives rather than in a prompt or an output
filter (Royse, 2026j). Learned intrinsic identity regulation is
an open milestone, and the model identifies itself as an AI.
Design, one line per component. Atom text → frozen
embedders 𝐸1..𝐾, 𝐾 ≥ 5, one per domain perspective → typed
slots (the constellation) → one trained adapter per sense →
𝐾 typed sense tokens per atom → a constellation predictor,
causal over atoms, trained from scratch → one constellation decoder per sense → predicted next slots → a byte-level
surface renderer with one cross-attention branch per sense
(vocabulary 258; the model has no tokenizer of its own) →
text → the same frozen 𝐸1..𝐾 re-measure the text → guard:
cos(𝐸𝑘 (text),𝑠ˆ𝑘 ) ≥ 𝜏𝑘 on every slot, else refuse. The embedders are the model’s sense organs on the way in and its guard
on the way out; nothing between them has seen a token as
meaning; no gradient reaches any embedder (weight hashes
checked before and after every epoch). The predictor works
in three steps per atom: choose the region of meaning the
next atom belongs to from a frozen codebook; decide how
many native windows the atom needs, or that the answer is
finished; place every sense’s slot inside that region.
The pilot (measured, 18 October 2026). Six pinned
shards (FineWeb-Edu, PubMed Central, CAP caselaw, EDGAR
10-K, arXiv abstracts, Wikipedia), 960,075 sentence atoms in
document order, each measured by twelve frozen embedders
(e5-base-v2, all-mpnet, gte-modernbert, qwen3-embedding0.6b, pubmedbert, medembed, legal-bert, bge-financial, finbert, specter2, allenai-specter, unixcoder) in fp32 at about
3,000–3,900 atoms per second per instrument. Slots were centred on their training-split mean because the raw vectors are
anisotropic (predicting the mean alone scored cosine 0.83).
A 38M-parameter predictor (twelve typed sense tokens per
atom, block-causal, one decoder per sense, residual output,
InfoNCE with the atom’s own slot excluded as a candidate)
reached held-out next-atom rank-1 of 0.257–0.382 against a
copy-current baseline of 0.178–0.328 (chance 0.0007, about
1,470 candidates per query): the predictor beat the copy baseline on 12 of 12 senses. A first version without own-atom
exclusion lost to copy on every sense and is recorded as superseded. Removing one sense’s input raised the other senses’
loss by +0.002 to +0.033, largest for qwen3, specter2 and legalbert, a first weak reading of which senses carry information
the others need. The byte renderer reached 0.693 bits per byte
conditioned on the atom’s own constellation against 5.178
with another atom’s: a 4.48-bit-per-byte conditioning gap, so
rendering is driven by the senses. Greedy exact match on 64
dev atoms was 7.8%; the rest were meaning-near paraphrases
with entity and number errors.
The guard, and what it measured. Authentic round
trips (render from the true constellation, re-measure with the
twelve embedders, require every slot ≥ 𝜏𝑘 at the authentic
10th percentile) passed on 62.1% of 512 evaluation windows.
Generated outputs (predict the next constellation, render, remeasure) passed 0.0%; the per-slot pass rate against the predicted slots was 0.0–3.3%, so the guard refused rather than
asserting. The reading is exact and is P2–P4 in one number: the predictor regresses the mean of a multimodal next
meaning, that point is off the manifold of real constellations,
the predicted slots’ cosine to the truth (0.25–0.40 per sense,
mean 0.36) is itself below 𝜏, and so no renderer could pass
this guard from these predictions. With a kernel-first snap
(retrieve the nearest real training constellation to the prediction jointly over all senses, render and guard that; pool of
200,000), acceptance rose to 78.3%, above authentic, and the
re-measured output’s cosine to the true next atom averaged
0.263 against 0.004 for a random atom. A snapped output is
26
Royse · The Calculus of Association Third edition · 30 October 2026
a retrieved real meaning re-rendered, not a newly composed
one; it proves the guard and decoder close the loop on real
meanings and does not prove composition. Planted rotated
and noisy copies of the first admitted instrument were rejected by the conditional-information test in all five anchor
families, so a copy is caught by D2 itself.
Full corpus scale (measured, 24–25 October 2026).
The programme then moved to a single real corpus at full
scale: 115,053 retained Ohio legal documents, 8.19 million
source atom occurrences, 6.36 million distinct measurement
inputs, read by six instruments (MPNet, CodeBERT, E5, FinBERT, PubMedBERT, SPECTER2) with every reading proven
from the stored bytes, every original byte reconstructable
from its atoms, and the corpus split by case before any fitting
(no linked pair crosses splits). Six full association graphs hold
381.6 million typed edges and typed evidence paths. A region
codebook trained on the full training split without collapse
(13–33% better reconstruction than constant baselines). The
completed surface decoder processed all 6,547,176 training
atoms in 51,150 updates; on 6,434 atom identities absent from
training, teacher-forced byte loss fell from 5.875 nats (untrained) to 3.971 with shuffled readings and 2.169 with the
correct readings, a 1.80-nat conditioning effect, with 6,424 of
6,434 unseen atoms favouring correct conditioning and zero
exact unseen reconstructions. On the same predicted inputs
the old decoder produced 0 of 16 valid UTF-8 atom completions and the corpus-trained decoder 14 of 16, with no correct
complete answer established. On region probabilities the final
model beat every one of five declared training-only baselines
in four of six source/split groups (Supreme Court DEV +0.285
nats per target, historical Cuyahoga +0.206; modern Cuyahoga −0.822), and the saved checkpoint history diagnosed
why: 76,708 consecutive Supreme-only document updates at
the end of the original training order, during which modernCuyahoga region loss rose from 6.803 to 7.654. Retention
loss is now measurable, and an interleaved schedule is implemented with its benefit unmeasured. Autonomous native
outputs still lost to copy-current and the training mean in 36
of 36 cells. A complete update over the longest real training
document (3,210 atoms) carried gradients through the full
history, saved model and optimiser, and reproduced the next
update after reopening: producer and cold process matched
gradients, decision records, weights and Adam state exactly,
and the restored continuation matched the uninterrupted
one. Qualified engineering: 28.8% / 13.8% / 10.5% less CUDA
update time on the three predictor architectures under an
exactness gate (a later energy-batching candidate failed the
gate and was rejected), and a 3.07–3.27× faster authenticated
reader. A 78.3M-parameter correction module over the frozen
corpus-trained parent (eight layers, width 512, separate native
attention branches per instrument, zero initial output projection so that it preserves the parent’s measured behaviour at
initialisation) is implemented; in a small three-update proof
its corrected loss was worse on all 40 scorable combinations,
retained as such. A serial program on one GPU is completing
the matched comparison of three predictor designs (shared,
own-slot, whole-proposals) over complete ordered answer
constellations with a learned end; as of 30 October 2026 the
paired qualification producer has completed 21 updates with
reopen checks and its automatic cold replay is running.
Senses, and the honest count. The first assay of 38
trained text instruments against five domain anchors used
a superseded method (pooled whole descriptions, 128-d projection, linear probe) and admitted one to four senses per
family. Those counts are under-readings, not limits, because
pooling costs about 0.2 bits per lane (Section 5.5) and that is
about the margin by which the rejected instruments missed.
The method of record reads anchors in chunks with the reference estimator; a restricted exact-context lower bound cleared
one-bit and XOR controls across five seeds and left zero-CMI
controls at zero (91 cases, 29 boundaries, 446 sealed-file readbacks on each host); the surrogate-centering proposal was
refused by the known-zero suite (Section 3.8). Native audio
(five candidate instruments, every channel and complete native windows preserved; 72 frontend checks, 20 full-stream
replays) and native vision (a pinned learned visual instrument, 416 observations, 231,309,312 visual bytes) are measured engineering paths; neither is yet a calibrated perception
sense. A universal channel record (surface, fields, relations,
time/history, provenance, co-reference, structure, behaviour,
perception) and a referent index (Wikidata as entity hub; verse
keys; repository and symbol ids) are implemented so that a
new source enters by writing channel records with zero new
lenses. The scoreboard is stated plainly: lossless intake, a
completed surface pass, durable learner mechanics and measurable learning signals are demonstrated; useful complete
answers, five admitted senses per atom, a calibrated guard,
continual learning without erasing prior gains, and the intrinsic identity loop remain open, and the thresholds that decide
them (≥ 0.05 conditional bits, ≤ 0.6 correlation, ≥ 5 admitted
senses, ≥ 0.95 held-out kernel recall) stay fixed.
Taken together, the pilot and the full-corpus run are the
first measured instances of a model whose entire input and
output are readings of frozen senses, whose reasoning happens between them, and whose refusal is computed by the
same senses that fed it. It is small, data-bound, cannot yet
compose a new meaning its own guard accepts, and has been
run under a discipline that records every negative beside its
fix. All of that is in the record; none of it is a claim beyond
the readback.
27
Royse · The Calculus of Association Third edition · 30 October 2026
6 The Register: Everything That Worked, and Everything the
Calculus Refused
Section 5 told the systems in order. This section lists their
results in two registers so that a reader can audit the claim
of Section 1.1 against the evidence in one place. Every row is
measured: read back from persisted bytes by me under fullstate verification; none has been independently adjudicated
unless the text says so. Development-set results are marked
as such. Dates are 2026.
6.1 Register of measured successes
Table 2 is the register, in three parts, ordered by system and
date.
6.2 Register of refusals: where the calculus declined,
and why that is the formula working
A system that admits instruments by measured bits and ships
a sufficiency gate owes the reader its negatives with the same
precision as its positives. Table 3 lists the cases where the
gate, the controls or the sealed test said no. Each is a success
of the method: the deficit was measured, named and obeyed.
6.3 Reading the two registers together
Three regularities run through both tables.
First, every positive is bounded by a stated negative in
the same programme. The legal engine that cannot fabricate a citation also cannot predict a judge, and says so. The
structured-data programme that reached 100% on development identity questions also failed its first sealed test and
admitted zero lenses in bits. The meaning-native model that
beat copy on twelve of twelve senses refused all of its own
unsnapped generations. This is not modesty; it is the shape
the data-processing inequality imposes on any honest system,
and the registers are its signature.
Second, the largest positive jumps came from changing
what an instrument was trained to notice, not from scale (Figure 4). Actors on events (8% → 93%); the entity objective
(5% → 98.99%); the behaviour objective (4.7% → 100%); the
relation objective (78.7% → 100%); own-atom exclusion (losing to copy → beating copy on 12/12); whole opinions instead
of captions (a lens from 15th to 5th). In each case the data was
the same and the model was small; the relation was different.
This is P1 (the corpus you train on is the perspective you get)
read as a design rule.
Third, the refusals are what make the positives believable.
The sealed test that failed at 98.47% is the reason the 100%
development results can be trusted as development results.
The kernel publication the ledger refused is the reason the
ledger’s zero breaks mean something. The known-zero suite
that ruled out an estimator is the reason the bits that remain
are worth reporting. A system that can say no is the only
kind whose yes means anything.
7 The Formula the Field Has Been Circling
For three decades the search for general intelligence has produced not one definition but several, each capturing a different
face of the same object and none naming the mechanism that
produces it. This section’s argument is unchanged from the
first edition; what has changed is that each face now has a
measured instance.
Intelligence as compression. Solomonoff induction
and Legg and Hutter’s universal intelligence (Legg & Hutter,
2007), with AIXI as its optimal agent, identify intelligence
with prediction under a complexity prior, which is compression; Delétang et al. (2024) and Huang et al. (2024) confirm
the link empirically. The limit is that AIXI is incomputable.
The calculus of association is the computable, grounded form:
compression of a corpus into its association structure, admitted in bits against a real outcome, with the kernel as the
computed minimal generating set (10.3% of a court, 11.0% of
a clinical corpus, 12% of a football store, 13.83% of a financial
set, shrinking as the panel differentiates).
Intelligence as generalisation. Chollet (2019) defines
intelligence as skill-acquisition efficiency, controlling for priors and experience. That is exactly this calculus’s economics:
a new skill is a named constellation region learned from 𝑂(𝑘)
grounded examples through a frozen panel (Theorem 1; a
50-clip voice; 2,698 memories for a style), generality comes
from the cross-domain cross-terms (a code encoder earning a
seat on a legal panel), and the differentiation contract admits
an instrument only by the new bits it adds. ARC-AGI tests
the symptom; the calculus proposes the mechanism.
Intelligence as world-modelling. LeCun (2022) argues
that autoregressive generation is a dead end and the path runs
through joint-embedding predictive architectures. The systems here are JEPAs; the organising principle the programme
lacks is that the joint embeddings are a panel of grounded
association instruments and prediction is membership in their
constellation. The meaning-native model is the JEPA that predicts the next constellation and is guarded by the instruments
that produced its inputs; ME-JEPA is the JEPA whose runtime
is physically audited end to end. In this account the skills
are named regions of the panel, and learning a new one is a
trained instrument plus an assay.
Intelligence as breadth × depth. Morris et al. (2024)
classify AGI by performance and generality because the mech28
Royse · The Calculus of Association Third edition · 30 October 2026
Table 2. Register of measured successes (part 1 of 3): the first-edition systems, the engine, and Leapable Law. Each row is an author-checked
readback of persisted artifacts.
System · date Result Principle Section
ClipCannon / TCT ·
Apr
Voice reproduced at mean WavLM SECS 0.961 (max 0.975; 9/10 ≥ 0.95; CI [0.951, 0.971]) from
a 50-clip centroid, best-of-12, encoder-matched; DNSMOS 3.93 clone vs 3.93 real
P1, P3; Thms 1, 2 5.1
ClipCannon / TCT ·
Apr
Shakespeare LoRA: SFT 1.12 / 98.9%; DPO 0.47 / 98.0% / margins 43.62; holds character under
prompt injection; emergent Golden-Age Spanish; public weights
P3 (cross-terms as
style fingerprint)
5.1
ClipCannon · Apr ConstellationGuard: cosine 1.0 on reference frames, stranger faces rejected below 0.5; voice
clone SECS > 0.95; 24,397 frames at ∼90% detection; ∼12,000 frame constellations → 188
micro-expressions recombinable under per-frame guards
Guard; kernel
hierarchy
5.1
Context Graph · Apr 13 frozen instruments, 92 signals/input; 399,777 chunks → 491 labels → 128 skills;
Shakespeare corpus 2,698 memories → ∼249,000 supervisory signals
DDA; constellations of
constellations
5.2
ME-JEPA career · May Five seeds: validation cosine 0.905 ± 0.044 (BCa 0.861–0.931), test 0.868 ± 0.068,
action-contrast 0.960 ± 0.043; no-action ablation 0.790 as predicted; fully auditable runtime
(25 column families + audit log + separate verifier); Zenodo release
P3; auditability 5.8
ME-JEPA-Code · Jun Oracle self-consistency 1.0 over 300 invocations; per-sensor decomposition localised the
deficit (swap_variable 0.23 bits; largest drop-one 0.031): the gate fired before training, as
designed
P4 (gate) 5.8
Calyx engine · Jun–Oct ∼570,000 lines Rust, 27 crates; constellation as native record; content-addressed lenses with
determinism probes; no-flatten, fail-closed, grounding-mandatory laws; Loom, Assay,
Lodestar, Sextant, Ward, Oracle, Anneal; hash-chained ledger with bit-for-bit reproduce; one
engine for vector/full-text/graph/time-series/document/relational on one workstation
All 5.4
Leapable Law · Jun–Jul Full scan of 10,798,347 opinions; 12,605 identities → 12,596 constellations + 9 aliases; 96,587
→ 96,537 Supreme Court opinions, zero overlap; 109,133 production constellations proven by
cold readback of every row; earliest opinion 1820-07-01; ingest 20.65 opinions/s; 75,576
anchors
Provenance; FSV 5.5
Leapable Law · Jul 33 candidate lenses → 15-lane production panel admitted by measured bits (code, security,
biomedical, patent, finance, insurance, citation encoders earned seats on a legal panel); VRAM
and CPU-fallback refusals typed; 7,190 MiB index pin, 6,452 MiB VRAM, one RTX 5090
P1, D1–D3 5.5
Leapable Law · Jul Truncation reversal: lane bits moved −0.193 to +0.086 and the ranking scrambled between
1,000-character heads and whole opinions (SPECTER2 15th → 5th); the superseded result kept
beside its correction
P1 5.5
Leapable Law · Jul Chunk-Multi vs pooled: medembed +0.213 bits, e5-base +0.205; awards rationed at 0.223 /
0.191 bits per GiB; a “free” sparse lane dropped at 0.078 bits/GiB
No-flatten; D2 5.5
Leapable Law · Jul 121 signals/opinion; 7,530,177 cross-terms; 1,343,074 edges; citation overlay 28,834 in-corpus +
119,463 frontier edges; generation-scoped acceptance
DDA; count 5.5
Leapable Law · Jul Kernel 1,298 of 12,596 (10.3%), recall 1.0 over 63 held-out queries vs 0.95 gate, groundedness
1.0, 1 m 43 s; doctrine kernel 331 of 3,282, recall 1.0 (𝑛 = 17); judge kernel 88 members over
862 opinions
Kernel 5.5
Leapable Law · Jul Sanctions shield: 12-citation fixture, 2 fabrications → NOT_IN_CORPUS, 1 real case on a
false proposition → LOW_SUPPORT; 3/3 planted defects caught; 12/12 agreement with
human review
P4 (structural
non-fabrication)
5.5
Leapable Law · Jul Delaware question refused OUT_OF_SCOPE with a byte-identical ledger head; fabricated
2029 case → NOT_IN_CORPUS with no mutation, locally and on the public site
P4 (refusal) 5.5
Leapable Law · Jul Judge intelligence with complete denominators (Boyle 𝑛 = 862, Keough 858, Kilbane 748);
dissent census 55 / 42 among 12,596; one unresolved author left unresolved; three impossible
tenures sealed by a 51,291-row census
Honest boundary 5.5
Leapable Law · Jul Ledger: 77,391 entries verified, zero breaks; grounded answers replayed to hash equality;
five-demo harness in ∼6 min across three runs with identical headline hash
Provenance 5.5
Leapable Law · Jul Search 18/20 known-item at rank 1, 20/20 within rank 3, all < 100 ms; bounded judge reads
91.9–122.4× faster, 49.4 GiB → 209.3 MiB peak; per-query index opening replaced by
once-per-slot batched search with exact parity
Engineering 5.5
Leapable Law · Jul Public console: 15 allowlisted read-only argv-template tools; server-side citation grounding
against the exact bytes read in the episode; Direct Answer / Supporting Authorities / Honest
Limits; physical health gate; served publicly during the demonstration period
P4; verifiability 5.5
anism is unknown. The mechanism is supplied: breadth is the
composition of designable instruments and their cross-terms
(one engine over video, code, case law, clinical knowledge,
money flows and football); depth is grounding to a real outcome (a Docker oracle, a recorded speaker, a cited authority,
a settled market, a reported cell).
Intelligence as scale. The dominant industrial bet has no
organising principle beyond emergence and has hit the data
wall because it counts Shannon-compressed tokens rather
than grounded associations. Its pure-symbolic form is Harnad’s dictionary-go-round at scale: association without an
anchor. A token model has no built-in way to say “I do not
29
Royse · The Calculus of Association Third edition · 30 October 2026
Table 2. Register of measured successes (part 2 of 3): the biomedical engine and the structured-data programme.
System · date Result Principle Section
Calyx biomedical · Jun 198,993 anchored records; 2,435,817 edges; 13,133,538 agreement terms; kernel 21,954 (11.0%)
with perfect held-out recall; spectral gap 0.94, two communities, 32 bridges
Count; kernel 5.6
Calyx biomedical · Jun Calibration: planted metformin → T2D recovered, null control zero; chain walks converge on
textbook asthma pharmacology; TNF inhibitors / psoriatic arthritis and CD4 agents / HIV at
the top; NF1 / selumetinib (approved) at the top of oncology; AUROC 1.0 on known positives,
0.86 time-split
P4 (grounding) 5.6
Calyx biomedical · Jun Novelty sweep 128 of 10,064,934; discovery chains 25,472 → 1,600 accepted hops; 48 A–B–C
hypotheses → 44 retained; typed graph 7,928 nodes / 116,753 edges; external validation across
a dozen databases
Compose 5.6
Calyx biomedical · Jun Atlas 1,877 hypotheses: 726 ready for review, 1,082 held with reasons, 69 calibration; 1,750
ranked drug combinations, all blocked fail-closed with the missing evidence named; 28
DrugComb matches
Fail-closed 5.6
Calyx biomedical · Jun Confounded FAERS signal (metformin + trametinib; 19 drugs, anticoagulant primary suspect)
classified as confounded, explained, and used to down-weight the family
P4 (gate) 5.6
Calyx biomedical · Jul Mechanistic-direction gate and blind-spot audit: BRAF/CFC/trametinib ready;
olaparib/Fanconi blocked GERMLINE_SYNTHETIC_LETHALITY_RISK;
tarextumab/CADASIL blocked DRUG_NOT_VIABLE; generic transcriptomic reversal
blocked; missing direction fails closed
Rejection ledger →
engine
5.6
Calyx biomedical ·
Jun–Jul
External source mining under fail-closed gates: ALMANAC 306,365 rows; CDCDB;
ClinicalTrials 204 hits; PubMed 301 hits / 568 rows / 510 extractions; Europe PMC 598 rows;
openFDA, FAERS 45 rows; DrugCentral 7,621 DDI; nSIDES 42,920,391 rows; every no-hit
preserved as a no-hit
Provenance 5.6
CalyxCash football ·
Oct 12
955,507 plays; 15,126 team-weeks; 49 candidates / 27 admitted; same-team-same-season 88.9%
vs best single 84.6%, flattened 15.9%, table columns 0.8%, text embedder 0.6%, chance 0.5%; all
margins with 95% intervals excluding zero
P3, P5; no-flatten 5.7
CalyxCash football ·
Oct 12
Actors on events: team identification 8% → 72% → 93%; who-and-how beside how-only lenses P3 (binding) 5.7
CalyxCash football ·
Oct 12
65 candidates / 57 admitted (∼21 independent); per-question rosters 92.0 / 40.2 / 29.3 / 47.4%;
kernel 1,796 (12%) at 96% held-out recall scanning 18% of the store; refinement generalises at
6,000 queries, not 1,000
Sec. 2.7; kernel 5.7
CalyxCash football ·
Oct 12
Impersonation guard 0.998 AUC vs 0.600; change detection 0.876 AUC untrained for it;
synthetic game identified 60.5%; component swap +0.168
Guard; compose 5.7
CalyxCash funds · Oct
13
OFR managers: 63.4% → 98.5% development P@10 (actors, coverage, reported zeros, five-lens
roster); with stopping 99.93% on 3,960 queries, all 2,688 scarce/empty cases pass; eight time
lenses in 23–27 s each; policy gate 1000/1000 vs 999/1000 proven
D4; stopping 5.7
CalyxCash funds · Oct
13
Kernel 176 → 166 of 1,200 (14.67% → 13.83%) on a ten-lens graph vs seven; two-lens graph
257 → 311; 1,239/1,280 held-out neighbours (96.8%) scanning 19.7% of the store
Kernel shrinks with
differentiation
3.5
CalyxCash native · Oct
13
Kraken bid/ask twins separated by native field roles: 10,530 / 10,530 slots restored; clock
mislabel repaired changing 9 labels and 0 of 154,264 values; peer-dynamics lens 14 of 19
sources to 100%
P5 (information must
be in the input)
5.7
CalyxCash native · Oct
13
Entity objective: cross-measurement 5% → 46% → 98.99% (three seeds); scope roles 55,530 /
55,530 (three seeds, 16 sources); composite actor/field key 100% on both identity questions,
three seeds, held-out actors
Train the relation 5.7
CalyxCash native · Oct
13
Mirror test: identity lens 3.7% on behaviour; behaviour lenses direction path 100/100/100%,
level order 99.78/99.95/100%, extrema 99.06/96.62/99.23%, knowledge pattern 100/99.997/100%,
rhythm 88–93% (Coinbase 6.3% named)
Identity ≠ behaviour 5.7
CalyxCash public
records · Oct 14
FEC / LDA / Congress / Regulations: namespace actor readout 100% in three seeds on every
dataset with ordinary queries; candidate totals 0.9% → 100%; 129,221 row instances recovered
from unindexed captures; inventory 612 → 613
P5; provenance 5.7
CalyxCash money
tables · Oct 14
BLS / FINRA: descriptions, actor control, actor events, all fields 100% in 12 datasets (23,500 /
23,500); seasonal phase 100% (23,760); calendar interval 100% (13,370); transition states 99.78%
→ 100%; source-date relation objective 78.7% → 100% (5,910), three seeds; split audit caught
610 would-be leaked rows
Train the relation 5.7
CalyxCash · Oct 14 Global calibrated stopping: all 2,376 development queries complete and clean for three
questions in three seeds, scarcity included; gap-from-best collapsed to 1 of 2,376
Absolute calibration 5.7
CalyxCash · Oct 14 Nested all-other 𝐺
2
implemented in the assay crate; effective-sample designs (150,547 pairs →
4,074 disjoint); 510 of 995 five-lens roster values ≥ 0.05 bits vs 39 of 995 in the full panel;
float32 drift 4.53 × 10−6
caught, float64 chosen, error < 10−14
Sec. 3.8 5.7
30
Royse · The Calculus of Association Third edition · 30 October 2026
Table 2. Register of measured successes (part 3 of 3): research works, money-flow intelligence, the hosted estate, and the meaning-native
model.
System · date Result Principle Section
CalyxCash research ·
Oct 15–26
Research works 219,842: shuffled-presentation completion gain exceeding linear references;
masked-clock variant not promoted; local associations over 305,563 works / 7,063,416 child
readings: 659 new field/query/candidate associations absent from root top-ten; 704-member
tie kept whole; 57 hosted comparisons exact; 34 MCP checks; 19 developer tools
Count; honest serving 5.7
CalyxCash money
flows · Sep–Oct
Money-state constellation: 658 instruments / 128,344 typed slots, eight families, six temporal
views, target-excluded explanation; dozens of milestones accepted by physical readback (e.g.,
1,394,003 / 686,346 / 617,981 checks); accounting identities, descriptive associations,
conditional explanations and causal effects kept separate
Grounded association,
not causality
5.7
CalyxCash
measurement · Sep
Measurement criterion made binding (a lens is weights learned from associations);
Chronos-Bolt contract measured (affine invariance cosine 1.000; window length part of
identity); design for series, ladder, record and prose lenses
P1, P5 5.7
CalyxCash hosted · Oct Hosted window on the estate: 613 sources, Cloudflare Worker with sign-in over a tunnel to
the local console; per-lens contribution bars on constellation search; scoreboard serving the
sealed 98.47% cohort with its failure disclosed; metered developer API and MCP
Product; honesty 5.7
MNLM pilot · Oct 18 960,075 atoms × 12 senses; 38M predictor beats copy on 12/12 senses (rank-1 0.257–0.382 vs
0.178–0.328; chance 0.0007); renderer 0.693 vs 5.178 bits/byte; guard: authentic 62.1%,
generated 0.0%, kernel-snapped 78.3%; grounding cosine 0.263 vs 0.004 random; planted copies
rejected in 5/5 families
P2–P4; Sec. 3.7 5.9
MNLM full corpus · Oct
24–25
115,053 documents; 8.19M atoms; 6.36M distinct inputs through six instruments; lossless byte
reconstruction; case-grouped split with no leakage; 381.6M typed edges; codebook 13–33%
over constant baselines
Intake; count 5.9
MNLM full corpus · Oct
25
Surface decoder over all 6,547,176 training atoms: unseen-identity byte loss 5.875 → 3.971
(shuffled) → 2.169 (correct), 1.80-nat conditioning gap, 6,424 / 6,434 favour correct; 14 / 16
valid UTF-8 atom completions vs 0 / 16; region probabilities beat all five baselines in 4 of 6
groups
Learning signal 5.9
MNLM full corpus · Oct
25
Retention loss measured and localised (76,708 Supreme-only updates; modern-Cuyahoga loss
6.803 → 7.654); full 3,210-atom update with exact cold restart (gradients, weights, Adam state,
continuation); CUDA update 28.8 / 13.8 / 10.5% faster under an exactness gate; reader
3.07–3.27×
Durable learner 5.9
MNLM · Oct 20–30 Native audio (5 instruments, 72 checks, 20 replays) and visual (416 observations, 231 MB)
banks; universal channel record and referent index; exact-context lower bound clears XOR
controls across five seeds with zero-CMI controls at zero; paired qualification producer
complete (21 updates) with cold replay running
Senses; estimator 5.9
know”; every system in Table 2 has one, and Table 3 is the
record of it being used.
Compression, generalisation, world-modelling and breadthtimes-depth are not four theories of intelligence; they are four
projections of one. The object they project is grounded association: a calculus that compresses a corpus into association
structure (the compression face), defines new skills from few
grounded examples (the generalisation face), predicts by constellation membership in a frozen joint-embedding panel (the
world-model face), and earns breadth from designable instruments while earning depth from grounding (the breadth ×
depth face). The claim is not that one more facet has been
found; it is that the facets are facets, and this is the thing.
7.1 Every AGI capability, and where it lives
If grounded association is the formula, the standard wish-list
of AGI capabilities should be a set of readings of one mechanism rather than a set of separate features to engineer. Table 4
maps each capability the field asks of AGI to its construct here,
with its status: measured (an anchor exists in Table 2), shipped
(substrate built and readable), or designed (mechanism specified, measurement pending).
The reading of Table 4 is the strong one. Every capability
the field enumerates for AGI has a named home in a single mechanism, most with measured anchors today and the
remainder as specified, buildable constructs over the same
frozen panel. What is not claimed is that the integrated system has been run end to end at human level; the status column
and the registers state exactly where measurement stands,
and Section 3.8 states where the measurement apparatus itself
is out of its valid regime. The architecture is complete; the
measurement is in progress; two of the rows (composing a
new meaning; intrinsic identity) are the open problems of Section 8.2. That distinction is the difference between a formula
and a finished proof, and this paper claims the formula.
8 Discussion
31
Royse · The Calculus of Association Third edition · 30 October 2026
Table 3. Register of refusals. Each row is a measured deficit that the system obeyed; together they are the evidence that the gate is real.
Programme · date What was refused What the refusal measured
ME-JEPA-Code · Jun No pass/fail predictor trained: 𝐼 (panel; oracle) ≈ 0.46 of the ∼1
bit required; signal only in the syntactic class
A panel of form-only sensors measures what code looks like, not
what it does; the gate fires before training
Leapable Law · Jul No judge-outcome product: joint panel 0.060 bits vs
𝐻 (𝑌 ) = 1.585; precedential assay refused at 𝑛 = 12 minority
rows
The corpus does not carry the outcome; and the joint estimate
below its own marginal exposed the estimator (Sec. 3.8)
Leapable Law · Jul Dissent-influence score not shipped: 0 of 28,834 citation edges
attributable to a stored dissent row
A representation deficit reported with its denominator, not a
plausible number
Leapable Law · Jul SPECTER2 “collapse” withdrawn; lexical sparse lane dropped;
structural lens dropped as unmeasurable; two int8 lenses refused
for CPU fallback
Measurement bias detected and corrected; bits per GiB; an
unmeasurable lane cannot be admitted by a measured contract
Leapable Law · Jul Kernel publication rolled back by the ledger’s own secret
scanner; fixed by schema, not by weakening the scanner; one of
five demo paths documented as a defect
The system refused itself and kept the record
Calyx biomedical · Jun All 1,750 drug combinations blocked; 1,082 hypotheses held;
olaparib/Fanconi, tarextumab/CADASIL, simufilam, ototoxic
“tinnitus treatments,” NF1/vemurafenib rejected
Fail-closed on missing safety and trial evidence; the target-match
fallacy named, then built into the engine as a gate
CalyxCash football ·
Oct
No market-beating forecast: 0.2152 vs sportsbook 0.2117; ∼15
information searches at zero; tabular FMs 0.984–0.996 correlated;
text/time-series embedders ≤ 0.03 bits on outcomes
The price already carried the bits; one instrument read five times
is one instrument; a text embedder does not read a table
CalyxCash funds · Oct
13
First sealed financial test failed at 98.47% (2026: 96.36%); kept as a
failure; console discloses it
Temporal drift after the training years; a sealed test opened once
cannot be reused as untouched acceptance
CalyxCash native · Oct
13
42 temporal candidate lenses: zero admitted; a frozen description
baseline was already perfect on identity
A fingerprint masquerades as meaning until the
direct-description control catches it (P5)
CalyxCash native · Oct
13
Composite identity lens scored 3.7% on behavioural retrieval;
exact-key lookup also perfect on identity
Identity carried faithfully is not behaviour inferred; the mirror
test separates them
CalyxCash football ·
Oct 13
Quarterback (3 lenses) and opponent-season (4 lenses) questions
refuse service pending recommissioning
D4: three or four lenses are not a meaning
CalyxCash · Oct 14 Zero lenses formally admitted in bits despite 100% retrieval on
development
Retrieval precision and admission in bits are different
achievements; sparse conditioning, no valid finite-sample
inference yet
CalyxCash · Oct 14 “Gap from best” stopping rule rejected (1 of 2,376); per-source
cutoffs rejected; prototype agreement rejected
A relative score has no anchor for what genuine looks like
CalyxCash research ·
Oct 22–26
Masked-clock model not promoted (worse than specialist in
every seed); typed clocks added zero local associations; no
semantic-confidence mapping for child cosines (0.998 coverage
with −0.107 whole-text cosine on different subjects)
Four clock readouts are one instrument; a raw child cosine is not
a confidence
CalyxCash geopolitics ·
Oct
Geopolitical frameworks withdrawn: country −0.131 bits vs
price, person −0.024 [−0.047, −0.005], news −0.004; forecasts
calibrated 96% → 96% yet withdrawn
Calibrated and uninformative is not a product
MNLM · Oct 18 Predictor v1 (no own-atom exclusion) superseded: lost to copy
on every sense; generated outputs 0.0% accepted by the guard
The guard refusing a mean-regressed prediction is the gate
working; the number says what to change
MNLM · Oct 18–19 First sense assay (pooled, linear probe) superseded; counts of 1–4
senses per family declared under-readings; no admitted panel;
serving gates false
The method of record is chunked with the reference estimator;
thresholds not lowered
MNLM · Oct 25 Surrogate-centering estimator ruled unusable: > 0.05
manufactured bits in 30 of 40 known-zero cells
A known-zero suite catches an estimator that creates
information from nothing
MNLM · Oct 25 Energy-batching speedup rejected at the exactness gate; 78.3M
correction module worse on 40/40 in a small proof and retained
as such; autonomous outputs lose to copy in 36/36 cells
Exactness before speed; a negative stays on record next to its
successor
8.1 The human senses, and the one difference
Read the five principles through the five human senses and
the analogy becomes exact rather than loose, which is the
only kind of analogy this paper permits itself. A retina is a
frozen transducer: its coding of light was fixed by evolution
on the statistics of the ancestral environment (its training
corpus), it reads any light in its medium, and the brain never
sees a photon, only the retinal code. The cochlea, the olfactory epithelium, the skin and the tongue are the same kind of
thing for their media. Each is total on its medium and corpusrelative in what it emphasises (P1). Each alone is an index:
the retinal code of a red patch is not “apple” (P2). Meaning is
cross-modal binding: the McGurk effect, in which the seen
lips change the heard syllable (McGurk & MacDonald, 1976),
is a cross-term between two senses, and it is the ordinary
case (P3). Grounding is action and outcome: pain, reward, the
object that is there when reached for (P4). And the limit is
the same: a person cannot know what no sense delivers and
no outcome has tested.
32
Royse · The Calculus of Association Third edition · 30 October 2026
Table 4. The standard AGI capability list, each as a reading of grounded association. The framework supplies a named mechanism for every
row; Tables 2 and 3 bound what is measured today.
AGI capability Asked for by Mechanism here Status
Generality across domains Morris et al. (2024) Designable instruments + cross-terms; one engine over video, code, case law,
biomedicine, money, sport, research works (nine systems)
measured
Fast skill acquisition Chollet (2019) A skill = a named region learned from 𝑂 (𝑘) grounded examples (Thm 1); a
structured-domain sense = one small contrastive lens trained in seconds to minutes
measured
Hierarchical, composable
skills
general desiderata Constellations of constellations; chunk → label → skill → ability (399,777 → 491 →
128); frames → micro-expressions → expressions
shipped
Concept formation /
abstraction
Gärdenfors (2000) Def(𝑡): centroid set + characteristic bindings names a region (Sec. 2.3); regions from
a frozen codebook in the MNLM
shipped
Transfer / analogy cognitive science The (︁𝑁
2
)︁
cross-terms as structured-analogy operator (style → Golden-Age Spanish;
component swap +0.168; a code encoder on law)
measured
Grounded world model LeCun (2022) Frozen JEPA panel anchored to a real oracle / recording / outcome / cell; sufficiency
gate 𝐼 ≥ 𝐻 before anything is trained
measured
Associative memory LeCun (2022) The recall-gated kernel as compression, index and answer path; per-instrument
rankings fused per question
measured
Query-adaptive search retrieval; Gärdenfors
(2014)
Per-question rosters and weights over named instruments (Eq. 5); control dimension
grows with 𝑁
measured
Self-verification /
calibration
Morris et al. (2024) Per-output guard 𝐺𝜏 with conformal thresholds; absolute stopping calibration;
monotonicity and known-zero controls on the estimator
measured
Honest refusal Kalai et al. (2025) NOT_IN_CORPUS, OUT_OF_SCOPE, Insufficient with per-sensor deficits;
0.0% self-acceptance of ungrounded generations
measured
Controllability / safety by
design
LeCun (2022) Identity-lock; structural non-fabrication (citations as content addresses);
argv-template tool confinement; append-only ledger
measured
Reading structured reality this paper (P5) Commissioned encoders on the domain’s own associations; actors on events; roles;
reported zeros; the mirror test
measured
(development)
Planning / reasoning LeCun (2022) Oracle consequence trees and abductive walks behind the sufficiency gate; kernel
hop chains as answer paths
shipped (gated)
Continual learning, no
forgetting
general desiderata Universal channel record + referent index (new source, zero new lenses); interleaved
schedules; retention loss now measurable
designed (in
progress)
Composing a new
meaning
this paper (Sec. 5.9) A predictor that samples a mode instead of regressing the mean; renderer trained on
predictor-noised constellations
designed (open)
Intrinsic identity / conduct Royse (2026j) Standard → Claim → Act → Echo → Correction in recurrent state and objectives,
with a fixed standard and revisable beliefs
designed (open)
The brain is a database filled by what the senses deliver
from reality; a constellation is a timestamp across all five
senses at once, and the associations among them are what
let a person derive meaning from a moment. The one difference is the one that makes the construction worth building.
A person has five senses, fixed by evolution. A machine’s
senses are instruments that can be manufactured by choosing
a corpus or training on a domain’s own rows (P1), admitted or
retired by measurement (P3), and added without limit, subject
only to hardware and to what the corpora hold about reality.
Five is where the machine’s meaning begins, matching the
human floor; nothing in the construction stops at five, and
the Leapable Law panel at fifteen and the football panel at
fifty-seven are the same machine with more senses. A new
sense is one trained instrument and one assay; its worth is
one number. That is why the growth loop (a sufficiency deficit
names the missing bits; a lens is proposed; the weave and kernel are recomputed) is a loop a brain cannot run on itself, and
why no count of today’s catalogue is a statement about the
ceiling. Kant’s account of experience (Kant, 1781) maps onto
this construction row by row (frozen instruments as forms of
intuition, in place before the observation and contentful because of where they came from; apprehension, reproduction
and recognition as measure, count and compose; the constellation as phenomenon; the anchor as the one place the thing
in itself pushes back; the sufficiency gate as the critique’s limit
on reason), with one departure: the forms are manufactured,
hash-pinned, uniform across every reader, and unlimited in
number (Royse, 2026m).
8.2 Limits and open problems
• Every number is author-checked. None has been independently adjudicated except where the text says so.
“Verified” is reserved for that, and this paper follows the
rule.
• Development is not acceptance. The structured-data
100% results are development results; the one sealed test
failed; the project-wide inventory is incomplete.
• Five senses are not yet shown in the meaning-native
model, and no panel there is admitted in bits. The rule
is not relaxed. Whether the public catalogue of text embedders contains five differentiated perspectives at all, or
whether they are near-copies of one web-text geometry
(four dense lenses at |𝜌| 0.76–0.98 suggest the latter), is
33
Royse · The Calculus of Association Third edition · 30 October 2026
open; the principle predicts that instruments trained from
scratch on disjoint corpora will clear D1 where overlapping web corpora do not, and that prediction is falsifiable
in one assay.
• Composition is not yet shown. The pilot closes the
loop on retrieved meanings and refuses composed ones.
The predicted slots sit at mean cosine 0.36 to the truth,
below 𝜏; the region codebook already in place and the
1.80-nat conditioning effect point at a predictor that samples a mode before placing slots and a renderer trained on
predictor-noised constellations.
• Joint panel bits are provisional pending an estimator
that carries the dimension; two proposals were refused by
the framework’s own controls. The nested 𝐺
2 on frozen
coarse alphabets for categorical readings and InfoNCEfamily bounds for continuous ones are the candidates, each
reported only with the known-zero suite passing beside it.
• Sealed data across every source is not yet at 100%. The
first sealed cohort lost 209 slots, 129 of them to stopping
rejections of true results and concentrated in 2025–2026;
drift-robust lenses with era-blocked positives and history
contracts that distinguish missing semantics from missing
observations come before a fresh sealed test is registered
and opened once.
• Continual learning that retains is measurable but not
solved: modern-Cuyahoga loss rose from 6.803 to 7.654
during 76,708 Supreme-only updates, and the interleaved
schedule’s benefit is unmeasured.
• The intrinsic identity loop is specified and not measured;
its anchor family (sealed, adjudicated conduct scenarios)
does not yet exist at scale, and the formula does not permit
a sense that reads no anchor.
• The anchor must be valid, not just consistent; validity
is audited separately from flakiness and remains the most
important open task on the code family.
• Fingerprints can pass standalone bits; only the controls
catch them, and they are binding.
• The guard is geometry and is strongest where the instrument’s training objective matches the property; style and
face guards are weaker evidence than the speaker guard.
• Structured senses are per domain; the measured count
of commissioned structured instruments that carried a nonidentity relation on sealed data is zero, because the sealed
tests have not been opened for them.
• The clinical corpus caps biomedical novelty at the
edge of taught consensus; the leads are rediscovery and
recombination, and none is experimentally validated.
• Nothing any of the systems emits is legal, medical
or financial advice; every output is a ranked, traceable,
provenance-backed hypothesis for expert review.
9 Conclusion
A frozen embedder is a measuring instrument that has compressed the association structure of its training corpus, and
the sense is designed by choosing what to remember or by
training on the associations a domain already holds. One
such reading is an index. Several, whose corpora differ, yield
meaning, because the relation between an atom’s coordinates
in different webs is a fact about the atom that no single web
contains. The differentiation contract (0.05 bits beyond the
panel about a real outcome, 0.6 correlation at most, frozen
weights, and five admitted senses before a meaning is asserted,
with no ceiling above five but hardware and the supply of
differentiated instruments) is the exact condition under which
a second instrument is a second perspective. None of it escapes circularity until a small grounded set touches outcomes
outside the symbol system, and the data-processing inequality
bounds everything that can be known from there, which is
why a system built this way can measure its own ceiling and
refuse at it. Weave the associations between atoms into a
graph and derive its minimal generating set, gated on recall,
and you have a memory that is a compression, an index and
an answer path at once, and that shrinks as the panel differentiates. Train a learner over the constellations instead of over
tokens and its input, its reasoning and its refusal all live in
the senses’ coordinates.
That is the formula. This paper is the report of building it as
infrastructure and running it against reality: an associationnative database; a legal engine over 109,133 opinions that
cannot fabricate a citation and declined to predict a judge; a
biomedical engine that screened 726 hypotheses and turned
its own rejection ledger into gates; a structured-data programme that taught tables to speak by commissioning senses
on their own associations and reached 100% in development
where the data held the answer, while recording the sealed
test it failed; a world-model runtime audited end to end, and a
code oracle the gate correctly refused; and a meaning-native
model that beat a copy baseline on every sense and accepted
none of its own ungrounded output. Across nine systems
the measured results, including the negatives, are consistent
with the five principles and in several cases are the principles’
own predictions. The largest gains came not from scale but
from changing what an instrument was trained to notice; the
refusals are what make the gains believable.
The wider claim is the one to end on. A word in a dictionary means nothing by itself; its meaning is the association
of the words that define it, and those words are themselves
empty without theirs. Meaning lives in the relations, not the
symbols, and bottoms out only at a small grounded anchor.
Intelligence is the machinery that measures, counts, differen34
Royse · The Calculus of Association Third edition · 30 October 2026
tiates and composes those relations against something real.
Human intelligence runs that machinery on a biological substrate through five senses. Artificial general intelligence is
the same machinery written down, with senses that can be
manufactured, admitted in bits, and added without limit. The
calculus of association is that form. If the thesis holds, the
way to a more capable system is not more tokens or more
synthetic data but more grounded association per real input,
measured honestly and refused honestly, which is the one
quantity this calculus was built to maximise.
10 Speculation: What This Means for Humanity
Everything before this section is measured or explicitly
marked as projected. This section is different. It is speculation: my reading of where the calculus leads if its principles
keep holding as the systems grow. Nothing here is a measured
result, and every forward claim should be read as projected.
I keep one discipline from the rest of the paper: each speculation starts from something that has already been built and
measured, and says what would have to be true for it to go
further.
10.1 The shift: from machines that guess to machines
that know where their knowledge ends
The deepest change is not a capability but a posture. Today’s
dominant systems are fluent and unaccountable: they produce
an answer to every question, and the burden of finding out
which answers are wrong falls on the person who reads them.
The systems in this paper invert that burden. A citation that
does not exist cannot be represented; a question outside the
corpus returns OUT_OF_SCOPE without writing anything; a
prediction the data cannot carry is refused with its deficit
named; a model’s own ungrounded output is rejected by the
senses that fed it. If that posture scales, the most valuable
property of machine intelligence stops being how much it can
say and becomes how precisely it can say what it does not
know.
I expect this to matter more than any single benchmark.
Trust between people rests on knowing where another person’s knowledge ends. A machine that can state its own
ceiling, in bits, against a real outcome, is the first kind of
machine that can be trusted the way an expert colleague is
trusted: not because it is always right, but because it tells you
when it is not in a position to be.
10.2 What the calculus unlocks
An end to the data wall as it is currently framed. The
data wall is a wall of tokens. Derived Data Abundance says
that every real input already carries 𝑁 +
(︁𝑁
2
)︁
structured signals for a panel of 𝑁 differentiated senses, and that the senses
can be added without limit. If that holds at scale, the supply
of training signal is set not by how much text humanity has
written but by how many differentiated instruments can be
built and how many grounded anchors exist. That is a supply
humanity can grow on purpose, from data it already owns,
without feeding a model its own output.
The dark half of human knowledge becomes readable.
Most of what institutions know lives in tables: ledgers, registries, clinical records, sensor logs, filings, inventories. Until
commissioned structured senses existed, a machine could only
query those tables by exact condition or predict one column
from the others. The CalyxCash programme showed that
small instruments trained on a table’s own associations can
answer “which records are like this one, in which respect, and
how confidently,” from chance to 100% in development. If that
generalises, every institution’s records become something
that can be asked questions in meaning rather than in syntax,
with the answer carrying its provenance back to the row.
Senses beyond the human five. A person has five senses
fixed by evolution. A machine built on this calculus can have
a sense for anything there is a corpus of associations for: a
sense for the legal register, for protein interaction, for supplychain fragility, for the rhythm of a market, for the behaviour
of a codebase under change. Each is one trained instrument
and one assay; its worth is one number. I expect the most
surprising discoveries of the next decade to come not from
bigger models but from new senses: instruments that perceive
associations no human was equipped to perceive, admitted
only because they carry measurable bits about something real.
Memory that can be audited. A recall-gated kernel is a
memory with a guarantee: the minimal set of records from
which the rest of a corpus can be recovered, tested on questions it has never seen. Extended to a person’s working life, a
company’s history or a nation’s laws, this is a form of memory
whose completeness can be checked and whose every answer
can be replayed from its stored bytes. Institutional memory
stops being a matter of who remembers and becomes a matter
of what the kernel can prove.
10.3 The system fully built out: a thousand senses, every modality, one meaning
Every system in this paper runs between seven and fifty-seven
senses. The construction sets no ceiling above five, so it is
worth describing what the machine looks like when the ceiling is set only by hardware and by the supply of differentiated
instruments: hundreds or thousands of frozen senses, spanning every modality, feeding one meaning-native model that
predicts and decodes across all of them at once.
The panel. Imagine 𝑁 = 1,000 admitted senses. Several hundred read text, each frozen on a different corpus of
associations: case law, clinical notes, patents, physics, poetry, scripture, source code, filings, forum discussion, each
35
Royse · The Calculus of Association Third edition · 30 October 2026
language’s own literature. Others read audio (speech identity, prosody, music, environmental sound), images and video
(faces, scenes, motion, documents, microscopy, satellite imagery), structured records (ledgers, registries, sensor streams,
market books, trial data), code under execution, and the outcomes of actions taken in the world. Every sense is frozen,
hash-pinned and admitted only because it adds at least 0.05
bits beyond the rest about some grounded outcome. None is
a copy of another; a copy would fail D1 and D2 and never be
seated.
The atom and its constellation. The unit is no longer
a sentence or a frame but a moment: whatever co-occurs in
one window of experience, a sentence spoken while a face
is seen while a record is open while a market moves. Every
sense that applies reads it. The constellation of that moment
holds up to a thousand typed slots, and Equation (7) gives its
nominal yield: 𝑁 +
(︁𝑁
2
)︁
= 1,000+499,500 = 500,500 structured
signals per atom. The realised yield is smaller, bounded by the
panel’s effective rank and by the data-processing inequality,
but even a small fraction of half a million differentiated relations per moment is a density of supervision no token stream
approaches. The cross-terms are where the new capability
lives: the relation between how a sentence sounds and what
a contract says, between a cell image and an adverse-event
report, between a code change and a market reaction. Each is
a fact about the moment that no single sense, and no single
modality, contains.
The model. The meaning-native learner of Section 5.9,
scaled. It takes in the constellation of each moment as typed
sense tokens, one adapter per sense, and predicts the next
constellation: first the region of meaning the next moment
belongs to, from a kernel-derived codebook; then how many
windows it needs; then every sense’s slot inside that region.
It does not reason in words, pixels or waveforms. It reasons
in the joint coordinates of a thousand perspectives, and the
words, pixels and waveforms exist only at the surface, rendered by one decoder per modality. A text decoder renders the
predicted meaning as language, an audio decoder as speech
in a locked voice, an image decoder as a picture, an action
decoder as a command to a tool. Every rendered output is
re-measured by the same thousand frozen senses, and it is
released only if every required slot clears its threshold. Fluency without grounding cannot pass, because the guard is the
panel itself.
What it would be able to do. Four things that no current
architecture does together.
• Predict meaning across modalities at once. Asked
what happens next in a moment that includes speech, a
document and a market feed, it predicts the next constellation jointly, so the predicted words, the predicted tone of
voice and the predicted movement in the record are one
prediction, consistent across every sense, rather than three
models’ guesses stitched together.
• Decode any meaning into any modality. A meaning
arrived at from images can be rendered as text; a meaning arrived at from a ledger can be rendered as speech; a
meaning arrived at from law can be rendered as an action.
The meaning is modality-free; only the decoder is not.
• Say exactly what it does not know, per sense. With
a thousand senses the sufficiency gate becomes a finegrained map: for any question it can name which senses
carry the bits, which are short, and by how much. The refusal becomes a diagnosis, and the diagnosis names which
new sense, or which new anchor, would close the gap.
• Grow itself under measurement. Each deficit is a commission for a new sense. A thousand-sense system with a
growth loop proposes the instrument it lacks, trains and
freezes it, assays it, and seats it only if it adds bits. The
panel grows the way the dictionary’s kernel was grounded:
one measured anchor at a time.
What it would cost, and how it would have to be built.
A thousand dense senses at a few hundred to a thousand dimensions each is on the order of 105
to 106 numbers per atom
before cross-terms, and the cross-terms cannot all be materialised for every atom. The fully built system would therefore
have to be selective by construction, and the calculus already
says how. Admission is per question, so a query activates
the roster of senses that carry bits for it, not all thousand.
The kernel is the memory, so the full constellation store is
needed only for its minimal generating set. Cross-terms are
woven where they carry information and left implicit where
they do not. And the senses themselves can be small: the
CalyxCash structured lenses are two-layer set transformers
producing 64 numbers, trained in seconds to minutes. The
limiting resources would be accelerator memory to keep the
active senses resident, storage for kernels and ledgers, and,
above all, the supply of grounded anchors to admit each new
sense against.
What would have to be solved first. The measured
work names the gates. Composition: the meaning-native
model must produce new constellations its own senses accept,
which the pilot does not yet do. Estimation: joint information
across a thousand senses is far beyond what today’s estimators can carry, so admission must stay conditional and per
question, with the known-zero and monotonicity controls as
standing tests. Differentiation at scale: a thousand senses are
worth only their effective rank, and the public catalogue of
text embedders already shows near-copies; the senses would
have to be manufactured on genuinely disjoint associations.
And grounding: every sense needs anchors in the world, and
a thousand senses need anchors in a thousand respects.
If those gates are cleared, the result is not a larger chatbot. It
is a machine that perceives the world through as many senses
as there are measured perspectives on it, holds a memory
that can prove what it contains, predicts meaning rather than
symbols, renders that meaning in whatever form a person or
a tool needs, and refuses, with the deficit named, wherever
its senses do not reach. That is what I take artificial general
36
Royse · The Calculus of Association Third edition · 30 October 2026
intelligence, built on the calculus of association, to look like.
10.4 Capabilities I expect to follow
These are projections from measured anchors, in rough order
of how directly they follow from what already runs.
• Professional research with structural honesty. Legal
research that cannot cite a case that does not exist, and that
says “the corpus does not contain enough to answer this”
when that is true, is already demonstrated on one jurisdiction. Extending it across jurisdictions, and to regulatory,
tax and compliance work, is engineering, not invention.
The same architecture applies to any field where a fabricated reference does real harm.
• Hypothesis engines for medicine and science. The
biomedical engine rediscovered approved therapies from
exam-level knowledge and learned to block the targetmatch fallacy as a gate. Fed with primary literature, trial
registries, omics data and adverse-event reports as separate
senses, I expect engines of this kind to hand laboratories
ranked, provenance-traced, pre-falsified hypotheses at a
rate no committee can match, while stopping, by design,
at the point where only an experiment can decide.
• Financial and public-records intelligence that separates association from causation. The money-state constellation already keeps accounting identities, descriptive
associations, conditional explanations and causal effects in
separate registers, and withdrew calibrated but uninformative forecasts. I expect regulators, journalists and citizens
to gain tools that can say what moved with what, through
which instruments, and how much of it is known, without
dressing correlation as cause.
• Software that understands what code does, not only
what it looks like. The code oracle refused to predict because a panel of form-only sensors could not see behaviour.
The fix it named, senses derived from execution and outcomes, points to code intelligence grounded in tests that
were actually run, where every claim about a change is
backed by the measured consequence of the change.
• Identity-locked generation as a safety primitive. A
guard that admits an output only when every frozen sense
agrees it belongs to a named region turns “stay in character,” “stay on policy” and “speak only in this voice” from
requests into checks. I expect this to become a standard
layer wherever generated output must stay within a defined identity, whether a brand, a clinical protocol or a
person’s own consented voice.
• Language models that predict meaning instead of tokens. The meaning-native model is small, data-bound and
cannot yet compose a new meaning its own guard accepts.
But it already reasons between senses and refuses at the
boundary. If composition is solved, I expect a class of language models whose every sentence is checked against the
senses that produced its meaning, whose training data can
be re-issued from the existing public record as grounded
constellations, and whose size is set by the kernel rather
than by the token count.
10.5 What a future with this technology might look
like
I will describe it concretely, because abstraction hides both
the promise and the risk.
A clinician asks a question about a rare presentation. The
answer arrives as a short list of hypotheses, each with the
records it rests on, the screens it passed, the evidence it still
lacks, and an explicit statement of which question no available
data can settle. The clinician spends their time on judgement,
not on checking whether the references exist.
A small business owner asks whether a contract clause is
enforceable in their state. The system answers with the controlling opinions, the path through the doctrine that connects
them, and a refusal where the corpus does not reach. The
answer is a starting point for a lawyer, not a substitute for
one, and it is honest about which it is.
A public servant asks how a change in interest rates moved
money through funds, banks and foreign holders over a quarter. The answer separates what the accounting forces, what
moved together, and what can be said about cause, and it
shows which of the three each sentence belongs to.
A researcher commissions a new sense: an instrument
trained on a corpus nobody had thought to treat as a perspective. The assay says it carries 0.07 bits about an outcome
that matters, beyond everything already on the panel. It is
admitted. The kernel shrinks. A pattern that was invisible
yesterday becomes a measured association today.
In this future the scarce resource is not text and not compute but grounded anchors: tests that were run, outcomes
that were observed, judgements that were recorded with
provenance. I expect the economic value of verified, welldocumented real-world outcomes to rise sharply, and the institutions that keep them carefully to become more important,
not less.
10.6 What it does not do, and what must be guarded
Speculation that lists only benefits is advertising. Four limits
carry over from the measured work.
It cannot know what no corpus holds. The dataprocessing inequality does not relax as systems grow. A future
built on this calculus will be very good at what the world has
recorded and silent about what it has not. That silence is honest, but it means the gaps in humanity’s records become the
gaps in its machines’ knowledge. Deciding what to measure
and record becomes a central social choice.
The anchors can be wrong. A noiseless oracle can be
an invalid one. A system that matches a biased or mistaken
anchor reproduces the error with precision. As anchors gain
economic value, the incentive to manufacture or corrupt them
grows, and their provenance has to be protected as carefully
as the systems themselves.
Senses are manufactured, so they can be manufac37
Royse · The Calculus of Association Third edition · 30 October 2026
tured badly or for harm. The same calculus that admits
a sense for protein interaction admits a sense for anything
with a corpus. The differentiation contract measures whether
a sense carries bits; it does not measure whether the question
it serves is a good one. The governance of what senses are
commissioned, and for what, is a human responsibility that
the mathematics cannot discharge.
Honesty is a design choice, not a default. Everything
in this paper refuses because it was built to refuse: fail-closed
paths, typed refusals, sealed tests, append-only ledgers. A
system built on the same mathematics without those invariants would be just as fluent and far less honest. I expect the
most important public question about systems of this kind
to be whether their refusals are real, and I expect the answer
to require independent replication, not the builder’s word,
including mine.
10.7 What would have to be true
For the future sketched here to arrive, four things would have
to hold, each of which is testable. Differentiated senses would
have to keep clearing the five-sense floor as domains multiply, rather than collapsing into near-copies of one web-text
geometry. Kernels would have to keep shrinking as panels differentiate, toward the dictionary’s one per cent, on corpora far
larger than those measured here. A meaning-native learner
would have to compose new meanings its own senses accept,
not only retrieve real ones. And sealed tests would have to
hold at the levels development results now reach. Each of
these is a measurement someone can run. If they hold, the
calculus of association is not one more model architecture but
a different foundation for machine intelligence: one in which
knowing, and knowing the limits of knowing, are the same
operation.
Declarations
Competing interests
I founded CalyxCash.com (a hosted money- and eventsintelligence service built on Calyx) and socialmedia2.com,
and I built and operated the Leapable Law demonstration. Calyx is source-available under the Business Source License 1.1.
No vendor-funded benchmark or commercial-performance
claim appears in this manuscript, and none of the systems’
outputs is legal, medical or financial advice.
Reproducibility and data availability
The Shakespeare LoRA and its model card are public (Royse,
2026f). The ME-JEPA release archive is on Zenodo (Royse,
2026g) with Docker and Apptainer images and pinned SHA256 digests. Calyx (Royse, 2026a), Context Graph (Royse,
2026d), ClipCannon (Royse, 2026c) and JIK (Royse, 2026e)
are public repositories. The CalyxCash service is at https:
//calyxcash.com; the Leapable Law console was a time-limited
demonstration and is no longer hosted. The Ohio corpus was
carved from the CourtListener bulk export (Free Law Project,
2026); the biomedical corpus is the union of PubMedQA (Jin
et al., 2019), MedQA (Jin et al., 2021), MedMCQA (Pal et al.,
2022) and MedXpertQA (Zuo et al., 2025). The Case 2 and
Case 3 subject-specific artefacts are withheld on consent and
dual-use grounds. I read back every measured figure in this
paper from persisted artifacts; the evidence records are retained with SHA-256 manifests and can be made available to
reviewers. The estimator failures reported in Section 3.8 are
reproducible from the stated configurations.
Acknowledgements
Drafting assistance: Claude (Anthropic), under my direction,
from my prior papers and measurement records as of 30 October 2026. I am responsible for the claims.
References
Aleithan, R., Xue, H., Mohajer, M. M., Nnorom, E., Uddin, G., & Wang, S.
(2024). SWE-Bench+: Enhanced coding benchmark for LLMs. https://arxi
v.org/abs/2410.06992
Alemohammad, S., Casco-Rodriguez, J., Luzi, L., Humayun, A. I., Babaei, H.,
LeJeune, D., Siahkoohi, A., & Baraniuk, R. G. (2024). Self-consuming generative models go MAD. The Twelfth International Conference on Learning
Representations (ICLR). https://arxiv.org/abs/2307.01850
Angelopoulos, A. N., & Bates, S. (2023). Conformal prediction: A gentle introduction. Foundations and Trends in Machine Learning, 16(4), 494–591.
https://doi.org/10.1561/2200000101
Ansari, A. F., Stella, L., Turkmen, C., Zhang, X., Mercado, P., Shen, H., Shchur,
O., Rangapuram, S. S., Pineda Arango, S., Kapoor, S., Zschiegner, J., Maddix, D. C., Wang, H., Mahoney, M. W., Torkkola, K., Wilson, A. G., BohlkeSchneider, M., & Wang, Y. (2024). Chronos: Learning the language of time
series. https://arxiv.org/abs/2403.07815
Bai, Y., Kadavath, S., Kundu, S., Askell, A., Kernion, J., Jones, A., Chen, A.,
Goldie, A., Mirhoseini, A., McKinnon, C., et al. (2022). Constitutional AI:
Harmlessness from AI feedback. https://arxiv.org/abs/2212.08073
Block, N. (1986). Advertisement for a semantics for psychology. Midwest
Studies in Philosophy, 10(1), 615–678. https://doi.org/10.1111/j.1475-4975
.1987.tb00558.x
Blum, A., & Mitchell, T. (1998). Combining labeled and unlabeled data with cotraining. Proceedings of the Eleventh Annual Conference on Computational
Learning Theory, 92–100. https://doi.org/10.1145/279943.279962
Braun, J., Eickhoff, C., Krueger, D., Bahrainian, S. A., & Krasheninnikov,
D. (2025). Understanding (un)reliability of steering vectors in language
models. https://arxiv.org/abs/2505.22637
Bridgman, P. W. (1927). The logic of modern physics. Macmillan.
38
Royse · The Calculus of Association Third edition · 30 October 2026
Chen, S., Liu, S., Zhou, L., Liu, Y., Tan, X., Li, J., Zhao, S., Qian, Y., & Wei,
F. (2024). VALL-E 2: Neural codec language models are human parity
zero-shot text to speech synthesizers. https://arxiv.org/abs/2406.05370
Chen, S., Wang, C., Chen, Z., Wu, Y., Liu, S., Chen, Z., Li, J., Kanda, N., Yoshioka,
T., Xiao, X., Wu, J., Zhou, L., Ren, S., Qian, Y., Qian, Y., Wu, J., Zeng, M.,
Yu, X., & Wei, F. (2022). WavLM: Large-scale self-supervised pre-training
for full stack speech processing. IEEE Journal of Selected Topics in Signal
Processing, 16(6), 1505–1518. https://doi.org/10.1109/JSTSP.2022.3188113
Chollet, F. (2019). On the measure of intelligence. https://arxiv.org/abs/1911
.01547
Coelho Mollo, D., & Millière, R. (2023). The vector grounding problem. https:
//arxiv.org/abs/2304.01481
Cormack, G. V., Clarke, C. L. A., & Buettcher, S. (2009). Reciprocal rank
fusion outperforms Condorcet and individual rank learning methods.
Proceedings of the 32nd International ACM SIGIR Conference on Research
and Development in Information Retrieval, 758–759. https://doi.org/10.114
5/1571941.1572114
Cover, T. M., & Thomas, J. A. (2006). Elements of information theory (2nd ed.).
Wiley. https://doi.org/10.1002/047174882X
Dasgupta, S., Littman, M. L., & McAllester, D. (2001). PAC generalization
bounds for co-training. Advances in Neural Information Processing Systems, 14. https://papers.nips.cc/paper_files/paper/2001/hash/4c144c47ecb
a6f8318128703ca9e2601-Abstract.html
de Saussure, F. (1916). Cours de linguistique générale. Payot.
Delétang, G., Ruoss, A., Duquenne, P.-A., Catt, E., Genewein, T., Mattern, C.,
Grau-Moya, J., Wenliang, L. K., Aitchison, M., Orseau, L., Hutter, M., &
Veness, J. (2024). Language modeling is compression. The Twelfth International Conference on Learning Representations (ICLR). https://arxiv.org/ab
s/2309.10668
Desplanques, B., Thienpondt, J., & Demuynck, K. (2020). ECAPA-TDNN: Emphasized channel attention, propagation and aggregation in TDNN based
speaker verification. Interspeech 2020, 3830–3834. https://doi.org/10.2143
7/Interspeech.2020-2650
Dohmatob, E., Feng, Y., Yang, P., Charton, F., & Kempe, J. (2024). A tale of
tails: Model collapse as a change of scaling laws. Proceedings of the 41st
International Conference on Machine Learning (ICML). https://arxiv.org/a
bs/2402.07043
Du, C., Fu, K., Wen, B., Sun, Y., Peng, J., Wei, W., Gao, Y., Wang, S., Zhang,
C., Li, J., Qiu, S., Chang, L., & He, H. (2025). Human-like object concept
representations emerge naturally in multimodal large language models.
Nature Machine Intelligence, 7(6), 860–875. https://doi.org/10.1038/s42256
-025-01049-z
Feng, Y., Dohmatob, E., Yang, P., Charton, F., & Kempe, J. (2024). Beyond
model collapse: Scaling up with synthesized data requires verification.
https://arxiv.org/abs/2406.07515
Firth, J. R. (1957). A synopsis of linguistic theory, 1930–1955. In Studies in
linguistic analysis (pp. 1–32). Blackwell.
Formal, T., Piwowarski, B., & Clinchant, S. (2021). SPLADE: Sparse lexical and
expansion model for first stage ranking. Proceedings of the 44th International ACM SIGIR Conference on Research and Development in Information
Retrieval, 2288–2292. https://doi.org/10.1145/3404835.3463098
Free Law Project. (2026). CourtListener bulk legal data. Retrieved October 30,
2026, from https://www.courtlistener.com/help/api/bulk-data/
Gärdenfors, P. (2000). Conceptual spaces: The geometry of thought. MIT Press.
https://doi.org/10.7551/mitpress/2076.001.0001
Gärdenfors, P. (2014). The geometry of meaning: Semantics based on conceptual
spaces. MIT Press. https://doi.org/10.7551/mitpress/9629.001.0001
Gerstgrasser, M., Schaeffer, R., Dey, A., Rafailov, R., Sleight, H., Hughes, J.,
Korbak, T., Agrawal, R., Pai, D., Gromov, A., Roberts, D. A., Yang, D.,
Donoho, D. L., & Koyejo, S. (2024). Is model collapse inevitable? Breaking
the curse of recursion by accumulating real and synthetic data. https://ar
xiv.org/abs/2404.01413
Goswami, M., Szafer, K., Choudhry, A., Cai, Y., Li, S., & Dubrawski, A. (2024).
MOMENT: A family of open time-series foundation models. https://arxiv
.org/abs/2402.03885
Harnad, S. (1990). The symbol grounding problem. Physica D: Nonlinear Phenomena, 42(1–3), 335–346. https://doi.org/10.1016/0167-2789(90)90087-6
Harris, Z. S. (1954). Distributional structure. Word, 10(2–3), 146–162. https:
//doi.org/10.1080/00437956.1954.11659520
Huang, Y., Zhang, J., Shan, Z., & He, J. (2024). Compression represents intelligence linearly. First Conference on Language Modeling (COLM). https://ar
xiv.org/abs/2404.09937
Huh, M., Cheung, B., Wang, T., & Isola, P. (2024). Position: The platonic representation hypothesis. Proceedings of the 41st International Conference
on Machine Learning (ICML), 235, 20617–20642. https://arxiv.org/abs/240
5.07987
Jimenez, C. E., Yang, J., Wettig, A., Yao, S., Pei, K., Press, O., & Narasimhan,
K. (2024). SWE-bench: Can language models resolve real-world GitHub
issues? The Twelfth International Conference on Learning Representations
(ICLR). https://arxiv.org/abs/2310.06770
Jin, D., Pan, E., Oufattole, N., Weng, W.-H., Fang, H., & Szolovits, P. (2021).
What disease does this patient have? A large-scale open domain question
answering dataset from medical exams. Applied Sciences, 11(14), 6421.
https://doi.org/10.3390/app11146421
Jin, Q., Dhingra, B., Liu, Z., Cohen, W., & Lu, X. (2019). PubMedQA: A dataset
for biomedical research question answering. Proceedings of the 2019 Conference on Empirical Methods in Natural Language Processing and the 9th
International Joint Conference on Natural Language Processing (EMNLPIJCNLP), 2567–2577. https://doi.org/10.18653/v1/D19-1259
Ju, Z., Wang, Y., Shen, K., Tan, X., Xin, D., Yang, D., Liu, Y., Leng, Y., Song, K.,
Tang, S., Wu, Z., Qin, T., Li, X.-Y., Ye, W., Zhang, S., Bian, J., He, L., Li,
J., & Zhao, S. (2024). NaturalSpeech 3: Zero-shot speech synthesis with
factorized codec and diffusion models. Proceedings of the 41st International
Conference on Machine Learning (ICML). https://arxiv.org/abs/2403.03100
Kalai, A. T., Nachum, O., Vempala, S. S., & Zhang, E. (2025). Why language
models hallucinate. https://arxiv.org/abs/2509.04664
Kant, I. (1781). Kritik der reinen vernunft. Hartknoch. Second edition 1787;
cited by A/B pagination.
Katz, J. J., & Fodor, J. A. (1963). The structure of a semantic theory. Language,
39(2), 170–210. https://doi.org/10.2307/411200
Kraskov, A., Stögbauer, H., & Grassberger, P. (2004). Estimating mutual information. Physical Review E, 69(6), 066138. https://doi.org/10.1103/PhysRev
E.69.066138
LeCun, Y. (2022, June 27). A path towards autonomous machine intelligence
(0.9.2). OpenReview. https://openreview.net/forum?id=BZ5a1r-kVsf
Lee, J., Lee, Y., Kim, J., Kosiorek, A. R., Choi, S., & Teh, Y. W. (2019). Set transformer: A framework for attention-based permutation-invariant neural
networks. Proceedings of the 36th International Conference on Machine
Learning (ICML), 97, 3744–3753. https://arxiv.org/abs/1810.00825
Legg, S., & Hutter, M. (2007). Universal intelligence: A definition of machine
intelligence. Minds and Machines, 17(4), 391–444. https://doi.org/10.1007
/s11023-007-9079-x
Levy, O., & Goldberg, Y. (2014). Neural word embedding as implicit matrix factorization. Advances in Neural Information Processing Systems,
27. https://proceedings.neurips.cc/paper/2014/hash/b78666971ceae55a8
e87efb7cbfd9ad4-Abstract.html
Longpre, S., Mahari, R., Lee, A., Lund, C., Oderinwale, H., Brannon, W., Saxena, N., Obeng-Marnu, N., South, T., Hunter, C., et al. (2024). Consent in
crisis: The rapid decline of the AI data commons. https://arxiv.org/abs/24
07.14933
Malkov, Y. A., & Yashunin, D. A. (2020). Efficient and robust approximate
nearest neighbor search using hierarchical navigable small world graphs.
IEEE Transactions on Pattern Analysis and Machine Intelligence, 42(4), 824–
836. https://doi.org/10.1109/TPAMI.2018.2889473
Mata v. Avianca, Inc., 678 F. Supp. 3d 443 (2023, June 22). https://law.justia.co
m/cases/federal/district-courts/new-york/nysdce/1:2022cv01461/57536
8/54
McGurk, H., & MacDonald, J. (1976). Hearing lips and seeing voices. Nature,
264(5588), 746–748. https://doi.org/10.1038/264746a0
39
Royse · The Calculus of Association Third edition · 30 October 2026
Morris, M. R., Sohl-Dickstein, J., Fiedel, N., Warkentin, T., Dafoe, A., Faust, A.,
Farabet, C., & Legg, S. (2024). Levels of AGI for operationalizing progress
on the path to AGI. Proceedings of the 41st International Conference on
Machine Learning (ICML). https://arxiv.org/abs/2311.02462
Nussbaum, Z., Morris, J. X., Duderstadt, B., & Mulyar, A. (2024). Nomic Embed: Training a reproducible long context text embedder. https://arxiv.or
g/abs/2402.01613
Osgood, C. E., Suci, G. J., & Tannenbaum, P. H. (1957). The measurement of
meaning. University of Illinois Press.
Ouyang, L., Wu, J., Jiang, X., Almeida, D., Wainwright, C. L., Mishkin, P.,
Zhang, C., Agarwal, S., Slama, K., Ray, A., et al. (2022). Training language
models to follow instructions with human feedback. Advances in Neural
Information Processing Systems, 35. https://arxiv.org/abs/2203.02155
Pal, A., Umapathi, L. K., & Sankarasubbu, M. (2022). MedMCQA: A large-scale
multi-subject multi-choice dataset for medical domain question answering. Proceedings of the Conference on Health, Inference, and Learning, 174,
248–260. https://arxiv.org/abs/2203.14371
Rafailov, R., Sharma, A., Mitchell, E., Ermon, S., Manning, C. D., & Finn, C.
(2023). Direct preference optimization: Your language model is secretly
a reward model. Advances in Neural Information Processing Systems, 36.
https://arxiv.org/abs/2305.18290
Rosch, E. (1975). Cognitive representations of semantic categories. Journal of
Experimental Psychology: General, 104(3), 192–233. https://doi.org/10.103
7/0096-3445.104.3.192
Ross, B. C. (2014). Mutual information between discrete and continuous data
sets. PLoS ONE, 9(2), e87357. https://doi.org/10.1371/journal.pone.0087357
Royse, C. (2026a). Calyx: An association-native database. https://github.com
/ChrisRoyse/Calyx
Royse, C. (2026b). Calyx: An association-native engine for biomedical hypothesis generation (Technical report, Parts I–III).
Royse, C. (2026c). ClipCannon: A multi-modal embedding architecture for
AI-driven video understanding, editing, and voice synthesis (Version 0.1.0).
https://github.com/ChrisRoyse/clipcannon
Royse, C. (2026d). Context graph. https://github.com/ChrisRoyse/contextgrap
h
Royse, C. (2026e). JIK: A from-scratch meaning-native language model that
predicts the next meaning, not the next token. https://github.com/ChrisRo
yse/JIK Research readouts of 18 and 25 October 2026.
Royse, C. (2026f). Shakespeare-lora-gemma4. Hugging Face. https://huggingf
ace.co/cabdru/shakespeare-lora-gemma4
Royse, C. (2026g, May). Dynamic / ME-JEPA v2.0.0-rc1: Audited world-model
runtime and verified training-corpus artifact. Zenodo. https://doi.org/10.5
281/zenodo.19977981
Royse, C. (2026h, June 4). The oracle and the kernel: A falsifiable, substratebounded theory of domain super-intelligence (Working paper).
Royse, C. (2026i, September). The database that cannot lie: Calyx, Leapable
Law, and the birth of association-native search (White paper).
Royse, C. (2026j, October). Reading the loop: A theory of identity under external
anchoring (Working paper, version 3).
Royse, C. (2026k, October 14). The Meaning Base: Re-issuing the public token
stock as grounded constellations and training the smallest capable model
on its kernel (Working paper).
Royse, C. (2026l, October 14). When the tables learned to speak: How the calculus of association gave structured data its own sense of meaning (White
paper). https://calyxcash.com
Royse, C. (2026m, October 18). The senses of a machine: First principles of
meaning from grounded association (Working paper). Corrected 19 October
2026.
Santhanam, K., Khattab, O., Saad-Falcon, J., Potts, C., & Zaharia, M. (2022). ColBERTv2: Effective and efficient retrieval via lightweight late interaction.
Proceedings of the 2022 Conference of the North American Chapter of the
Association for Computational Linguistics: Human Language Technologies,
3715–3734. https://doi.org/10.18653/v1/2022.naacl-main.272
Shumailov, I., Shumaylov, Z., Zhao, Y., Papernot, N., Anderson, R., & Gal, Y.
(2024). AI models collapse when trained on recursively generated data.
Nature, 631(8022), 755–759. https://doi.org/10.1038/s41586-024-07566-y
Sridharan, K., & Kakade, S. M. (2008). An information theoretic framework
for multi-view learning. Proceedings of the 21st Annual Conference on
Learning Theory (COLT), 403–414. https://www.learningtheory.org/colt2
008/papers/94-Sridharan.pdf
Steyvers, M., & Tenenbaum, J. B. (2005). The large-scale structure of semantic
networks: Statistical analyses and a model of semantic growth. Cognitive
Science, 29(1), 41–78. https://doi.org/10.1207/s15516709cog2901_3
Swanson, D. R. (1986). Fish oil, Raynaud’s syndrome, and undiscovered public
knowledge. Perspectives in Biology and Medicine, 30(1), 7–18. https://doi.o
rg/10.1353/pbm.1986.0087
van den Oord, A., Li, Y., & Vinyals, O. (2018). Representation learning with
contrastive predictive coding. https://arxiv.org/abs/1807.03748
Villalobos, P., Ho, A., Sevilla, J., Besiroglu, T., Heim, L., & Hobbhahn, M.
(2024). Position: Will we run out of data? Limits of LLM scaling based on
human-generated data. Proceedings of the 41st International Conference on
Machine Learning (ICML). https://arxiv.org/abs/2211.04325
Vincent-Lamarre, P., Blondin Massé, A., Lopes, M., Lord, M., Marcotte, O., &
Harnad, S. (2016). The latent structure of dictionaries. Topics in Cognitive
Science, 8(3), 625–659. https://doi.org/10.1111/tops.12211
Wang, X., Gao, T., Zhu, Z., Zhang, Z., Liu, Z., Li, J., & Tang, J. (2021). KEPLER:
A unified model for knowledge embedding and pre-trained language representation. Transactions of the Association for Computational Linguistics,
9, 176–194. https://doi.org/10.1162/tacl_a_00360
Wang, Y., Pradel, M., & Liu, Z. (2025). Are “solved issues” in SWE-bench really
solved correctly? An empirical study. https://arxiv.org/abs/2503.15223
White, A. S., Reisinger, D., Sakaguchi, K., Vieira, T., Zhang, S., Rudinger,
R., Rawlins, K., & Van Durme, B. (2016). Universal decompositional semantics on universal dependencies. Proceedings of the 2016 Conference on
Empirical Methods in Natural Language Processing, 1713–1723. https://doi
.org/10.18653/v1/D16-1177
Xu, Y., Zhao, S., Song, J., Stewart, R., & Ermon, S. (2020). A theory of usable
information under computational constraints. International Conference
on Learning Representations (ICLR). https://arxiv.org/abs/2002.10689
Zhai, X., Mustafa, B., Kolesnikov, A., & Beyer, L. (2023). Sigmoid loss for
language image pre-training. 2023 IEEE/CVF International Conference on
Computer Vision (ICCV), 11941–11952. https://doi.org/10.1109/ICCV5107
0.2023.01100
Zou, A., Phan, L., Chen, S., Campbell, J., Guo, P., Ren, R., Pan, A., Yin, X.,
Mazeika, M., Dombrowski, A.-K., et al. (2023). Representation engineering: A top-down approach to AI transparency. https://arxiv.org/abs/2310
.01405
Zuo, Y., Qu, S., Li, Y., Chen, Z., Zhu, X., Hua, E., Zhang, K., Ding, N., & Zhou,
B. (2025). MedXpertQA: Benchmarking expert-level medical reasoning
and understanding. https://arxiv.org/abs/2501.18362
40