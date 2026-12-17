# Stability decision draft (ROADMAP row A6)

Status: a draft for the first adopter and CireSnave to decide from. Nothing here is decided and
no code follows from it. Written at 0.3.47 (`origin/main`, 2026-12-17). No consumer uses the API yet
(`docs/ADOPTION.md`), so this is reasoning from the code, not from complaints.

## The question

Today the crate is `0.3.x`. Pre-1.0 a breaking change moves the second number (0.4.0). The decision
is which of three paths to take once someone has used the API, and which public enums stay
exhaustive (a host must handle every variant, and adding one is breaking) or become
`#[non_exhaustive]` (a host keeps a fallback arm, and adding one is not breaking).

## What is exhaustive today, and why that is on purpose

Fail-closed decisions are exhaustive, so the compiler makes a host handle every case and a new
case cannot be silently treated as "clean":

| Enum | Variants say | Keep exhaustive? |
|---|---|---|
| `MatchOutcome` (`Clean`, `Unavailable`, `Match`) | the answer to "may this be published" | **yes**: a new outcome must break the build, not fall to a default |
| `Unavailable` (8 reasons) | why a scan could not answer | **yes, with a cost**: a new reason is a breaking change; the reasons are the provider-failure causes a host maps to hold |
| `Screening` and `ScreenHold` | block, hold, allow | **yes**, same reason as `MatchOutcome` |
| `Step`, `Status`, `HoldReason` (report) | what the host must do next | **yes**: a host that ignores a new step would stall or skip a duty |
| `EvidenceState`, `EvidenceEvent`, `CaseEvidence`, `FileDisposition` | evidence file state machine | **yes**: transitions are checked exhaustively |
| `CaseKind`, `ReviewOutcome`, `ClearApproval`, `HoldTarget`, `RetentionPurpose`, `ViewBasis` | who may do what to a case | **yes**: a new purpose or approval changes duties |
| `Classification`, `MatchType`, `RetryDecision`, `DestinationAnswer`, `SetupState` | small closed sets | **yes**, but `Classification` and `MatchType` are the likeliest to grow when a provider adds a category |

Already `#[non_exhaustive]` (a reason can be added without breaking): every error enum
(`FrameError`, `HexError`, `RequestError`, `ProtocolError`, `BuildError`, `IdError`, `CaseError`,
`Ineligible`, `ReleaseRefusal`, `RetractError`, `SignalError`, `ClassifierError`), plus `Event`,
`FinishNote`, `DestructionBasis`, `SlotKind`, `HttpMethod`, `HashKind`, `Expect`.

## Three options

1. **Stay on 0.3.x until a consumer says what hurts.** Cost: nothing now; the adopter learns the
   shape may change at the next 0.n. Risk: low, since nobody depends on it yet.
2. **Cut 0.4.0 after the first adoption**, with the exhaustive and non-exhaustive split above
   frozen except for the two "likeliest to grow" enums, which become `#[non_exhaustive]` only if the
   adopter's provider already has a category the crate lacks. Cost: one breaking release; the
   adopter's code changes once.
3. **Go to 1.0 with this split.** Cost: every exhaustive enum above is then a major-version
   promise; adding a provider failure reason or a duty means 2.0. Benefit: the strongest signal to
   consumers. Not advised while the provider profiles (A23) and the host loop (A22, A25) are unproven.

## Recommendation (plain words)

Option 2. Keep the fail-closed enums exhaustive: that is the design, not an accident. Wait for the
first real adopter before freezing anything, because the two things that could still change the
shape (what a provider's answer carries, and what the Lightbulb host needs at its handler) are
answered by A22 and A23. Revisit 1.0 only after both consumers have shipped on it.

## What the first adopter should tell us

- Did any `match` on a fail-closed enum need a wildcard arm to compile? (That is a sign it should
  not be exhaustive, or that the host is about to treat a new case as clean.)
- Did a provider answer carry something `MatchOutcome` or `MatchDetail` could not hold?
- Did the `ScreenedFrame` token (A22) belong at the API boundary or only at the handler?
