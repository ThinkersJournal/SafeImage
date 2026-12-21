// SPDX-License-Identifier: MIT OR Apache-2.0
//! Row A6, the part that needs no adopter: a stand-in for a downstream host that matches every
//! fail-closed enum **without a wildcard arm**. Each function below stops compiling the moment a
//! variant is added, so adding one to any of these enums is a visible, deliberate breaking change
//! and never a silent fall-through to "clean". The list of enums is the "keep exhaustive" column of
//! `docs/STABILITY-DRAFT.md`. If one of them should become `#[non_exhaustive]` the decision belongs
//! to that draft, and the function for it is deleted in the same change.
//!
//! A wildcard arm on an exhaustive enum is a compile warning (`unreachable_patterns`), so a host that
//! needed one would see it, which is the signal the draft asks the first adopter to report.

use safeimage::evidence::{
    CaseEvidence, CaseKind, ClearApproval, EvidenceEvent, EvidenceState, FileDisposition,
    HoldTarget, RetentionPurpose, ReviewOutcome, ViewBasis,
};
use safeimage::matcher::{Classification, MatchOutcome, MatchType, RetryDecision, Unavailable};
use safeimage::report::{DestinationAnswer, HoldReason, SetupState, Status, Step};
use safeimage::screening::{ScreenHold, Screening};

fn matchoutcome_arms(x: &MatchOutcome) -> u8 {
    match x {
        MatchOutcome::Clean { .. } => 0,
        MatchOutcome::Unavailable { .. } => 1,
        MatchOutcome::Match { .. } => 2,
    }
}

fn unavailable_arms(x: &Unavailable) -> u8 {
    match x {
        Unavailable::NotConfigured => 0,
        Unavailable::Disabled => 1,
        Unavailable::Timeout => 2,
        Unavailable::ServerError => 3,
        Unavailable::Throttled => 4,
        Unavailable::CredentialsRefused => 5,
        Unavailable::MalformedResponse => 6,
        Unavailable::TestValueInProduction => 7,
    }
}

fn classification_arms(x: &Classification) -> u8 {
    match x {
        Classification::Other { .. } => 0,
        Classification::HarmfulAbusive => 1,
        Classification::Csam => 2,
    }
}

fn matchtype_arms(x: &MatchType) -> u8 {
    match x {
        MatchType::Near => 0,
        MatchType::Exact => 1,
    }
}

fn retrydecision_arms(x: &RetryDecision) -> u8 {
    match x {
        RetryDecision::Retry { .. } => 0,
        RetryDecision::Stop => 1,
    }
}

fn screening_arms(x: &Screening) -> u8 {
    match x {
        Screening::Allow { .. } => 0,
        Screening::Hold { .. } => 1,
        Screening::Blocked { .. } => 2,
    }
}

fn screenhold_arms(x: &ScreenHold) -> u8 {
    match x {
        ScreenHold::Unavailable { .. } => 0,
        ScreenHold::LowQuality { .. } => 1,
        ScreenHold::ClassifierFlag { .. } => 2,
    }
}

fn step_arms(x: &Step) -> u8 {
    match x {
        Step::Submit => 0,
        Step::Upload { .. } => 1,
        Step::Describe { .. } => 2,
        Step::Finish => 3,
        Step::Retract => 4,
        Step::Wait { .. } => 5,
        Step::Hold { .. } => 6,
        Step::Done => 7,
    }
}

fn status_arms(x: &Status) -> u8 {
    match x {
        Status::AwaitingCredentials => 0,
        Status::Pending => 1,
        Status::Submitted => 2,
        Status::Finished => 3,
        Status::Failed => 4,
        Status::RetractPending => 5,
        Status::Withdrawn => 6,
    }
}

fn holdreason_arms(x: &HoldReason) -> u8 {
    match x {
        HoldReason::AwaitingCredentials => 0,
        HoldReason::Failed => 1,
    }
}

fn destinationanswer_arms(x: &DestinationAnswer) -> u8 {
    match x {
        DestinationAnswer::Accepted { .. } => 0,
        DestinationAnswer::Transient => 1,
        DestinationAnswer::AuthRefused => 2,
        DestinationAnswer::Invalid { .. } => 3,
        DestinationAnswer::AlreadyFinished => 4,
        DestinationAnswer::WindowExpired => 5,
        DestinationAnswer::Unknown { .. } => 6,
    }
}

fn setupstate_arms(x: &SetupState) -> u8 {
    match x {
        SetupState::NoDestinationsConfigured => 0,
        SetupState::Prompts { .. } => 1,
        SetupState::Ready => 2,
    }
}

fn evidencestate_arms(x: &EvidenceState) -> u8 {
    match x {
        EvidenceState::Pending => 0,
        EvidenceState::Present => 1,
        EvidenceState::Failed => 2,
        EvidenceState::Missing => 3,
        EvidenceState::FileWithoutEvidence => 4,
    }
}

fn evidenceevent_arms(x: &EvidenceEvent) -> u8 {
    match x {
        EvidenceEvent::PutSucceeded => 0,
        EvidenceEvent::PutFailed => 1,
        EvidenceEvent::ObjectMissing => 2,
        EvidenceEvent::DecidedWithoutEvidence { .. } => 3,
    }
}

fn caseevidence_arms(x: &CaseEvidence) -> u8 {
    match x {
        CaseEvidence::Failed => 0,
        CaseEvidence::Pending => 1,
        CaseEvidence::Present => 2,
    }
}

fn filedisposition_arms(x: &FileDisposition) -> u8 {
    match x {
        FileDisposition::SendWithFile => 0,
        FileDisposition::SendWithoutFile => 1,
        FileDisposition::Hold => 2,
    }
}

fn casekind_arms(x: &CaseKind) -> u8 {
    match x {
        CaseKind::KnownHash => 0,
        CaseKind::Classifier => 1,
        CaseKind::RemovalRequest => 2,
        CaseKind::ModeratorSighting => 3,
    }
}

fn reviewoutcome_arms(x: &ReviewOutcome) -> u8 {
    match x {
        ReviewOutcome::Confirmed => 0,
        ReviewOutcome::FalsePositive => 1,
    }
}

fn clearapproval_arms(x: &ClearApproval) -> u8 {
    match x {
        ClearApproval::One(..) => 0,
        ClearApproval::Two(..) => 1,
    }
}

fn holdtarget_arms(x: &HoldTarget) -> u8 {
    match x {
        HoldTarget::ServingKey => 0,
        HoldTarget::EvidenceKey => 1,
    }
}

fn retentionpurpose_arms(x: &RetentionPurpose) -> u8 {
    match x {
        RetentionPurpose::Audit => 0,
        RetentionPurpose::LegalPreservation => 1,
    }
}

fn viewbasis_arms(x: &ViewBasis) -> u8 {
    match x {
        ViewBasis::ServedUnderGrant { .. } => 0,
        ViewBasis::AttestedSighting { .. } => 1,
    }
}

#[test]
fn every_fail_closed_enum_is_matched_without_a_wildcard() {
    // The matches above are the test: they must compile. Naming each function here keeps it used.
    let pinned: usize = [
        matchoutcome_arms as fn(&MatchOutcome) -> u8 as usize,
        unavailable_arms as fn(&Unavailable) -> u8 as usize,
        classification_arms as fn(&Classification) -> u8 as usize,
        matchtype_arms as fn(&MatchType) -> u8 as usize,
        retrydecision_arms as fn(&RetryDecision) -> u8 as usize,
        screening_arms as fn(&Screening) -> u8 as usize,
        screenhold_arms as fn(&ScreenHold) -> u8 as usize,
        step_arms as fn(&Step) -> u8 as usize,
        status_arms as fn(&Status) -> u8 as usize,
        holdreason_arms as fn(&HoldReason) -> u8 as usize,
        destinationanswer_arms as fn(&DestinationAnswer) -> u8 as usize,
        setupstate_arms as fn(&SetupState) -> u8 as usize,
        evidencestate_arms as fn(&EvidenceState) -> u8 as usize,
        evidenceevent_arms as fn(&EvidenceEvent) -> u8 as usize,
        caseevidence_arms as fn(&CaseEvidence) -> u8 as usize,
        filedisposition_arms as fn(&FileDisposition) -> u8 as usize,
        casekind_arms as fn(&CaseKind) -> u8 as usize,
        reviewoutcome_arms as fn(&ReviewOutcome) -> u8 as usize,
        clearapproval_arms as fn(&ClearApproval) -> u8 as usize,
        holdtarget_arms as fn(&HoldTarget) -> u8 as usize,
        retentionpurpose_arms as fn(&RetentionPurpose) -> u8 as usize,
        viewbasis_arms as fn(&ViewBasis) -> u8 as usize,
    ]
    .len();
    assert_eq!(pinned, 22);
}
