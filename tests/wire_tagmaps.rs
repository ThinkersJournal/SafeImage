// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tag maps of the layer 2, 3 and 4 wire codecs: every variant gets its documented tag byte and
//! decodes back to itself. Written for the 70 mutants `cargo-mutants` left uncaught in `src/wire/`
//! at 6a59758 (docs/MUTATION.md): a deleted arm, a constant tag, an encoder that writes nothing.
//! Covers `status`, `step`, `answer`, `put_event`, the optional strings and the evidence state tags;
//! the evidence `kind` and `case` arms are not covered here.
#![cfg(feature = "wire")]

use safeimage::evidence::EvidenceState;
use safeimage::report::{
    DestinationAnswer, Event, FileProgress, FinishNote, HoldReason, ReportState, Status, Step,
};
use safeimage::wire::codec::CodecError;
use safeimage::wire::evidence_codec::{state_from_tag, state_tag};
use safeimage::wire::report_codec::{
    decode_answer, decode_state, decode_step, encode_answer, encode_applied, encode_state,
    encode_step,
};

#[test]
fn evidence_state_tags_are_0_to_4_and_5_is_unknown() {
    let all = [
        (EvidenceState::Pending, 0u8),
        (EvidenceState::Present, 1),
        (EvidenceState::Failed, 2),
        (EvidenceState::Missing, 3),
        (EvidenceState::FileWithoutEvidence, 4),
    ];
    for (s, t) in all {
        assert_eq!(state_tag(s), t, "{s:?}");
        assert_eq!(state_from_tag(t), Ok(s), "tag {t}");
    }
    assert_eq!(state_from_tag(5), Err(CodecError::UnknownTag));
}

fn full_state(status: Status) -> ReportState {
    ReportState {
        status,
        attempts: 3,
        next_attempt_at: Some(1_700_000_000),
        report_id: Some("R-1".to_string()),
        files: vec![
            FileProgress {
                uploaded: true,
                described: false,
            },
            FileProgress {
                uploaded: false,
                described: true,
            },
        ],
        last_code: Some("code".to_string()),
        abandoned_ids: vec!["old".to_string()],
        finish_note: Some(FinishNote::FinishedBeforeRetract),
    }
}

#[test]
fn every_status_has_its_tag_byte_and_round_trips() {
    let all = [
        (Status::AwaitingCredentials, 0u8),
        (Status::Pending, 1),
        (Status::Submitted, 2),
        (Status::Finished, 3),
        (Status::Failed, 4),
        (Status::RetractPending, 5),
        (Status::Withdrawn, 6),
    ];
    for (status, tag) in all {
        let s = full_state(status);
        let bytes = encode_state(&s);
        assert_eq!(bytes[0], 1, "version byte");
        assert_eq!(bytes[1], tag, "{status:?}");
        assert_eq!(decode_state(&bytes), Ok(s), "{status:?}");
    }
    // A tag above 6 is unknown, never a status.
    let mut bytes = encode_state(&full_state(Status::Pending));
    bytes[1] = 7;
    assert_eq!(decode_state(&bytes), Err(CodecError::UnknownTag));
}

#[test]
fn state_optionals_and_finish_notes_round_trip() {
    let mut plain = ReportState::new(1, true);
    plain.report_id = None;
    plain.last_code = None;
    plain.finish_note = None;
    plain.next_attempt_at = None;
    assert_eq!(decode_state(&encode_state(&plain)), Ok(plain.clone()));
    let mut some = plain.clone();
    some.report_id = Some(String::new());
    some.last_code = Some("xyzzy".to_string());
    assert_eq!(decode_state(&encode_state(&some)), Ok(some));
    for note in [
        FinishNote::AlreadyFinished,
        FinishNote::FinishedBeforeRetract,
    ] {
        let mut s = plain.clone();
        s.finish_note = Some(note);
        assert_eq!(decode_state(&encode_state(&s)), Ok(s));
    }
}

#[test]
fn every_step_has_its_tag_byte_and_round_trips() {
    let all: [(Step, Vec<u8>); 9] = [
        (Step::Submit, vec![1, 0]),
        (Step::Upload { file: 2 }, vec![1, 1, 2, 0, 0, 0]),
        (Step::Describe { file: 3 }, vec![1, 2, 3, 0, 0, 0]),
        (Step::Finish, vec![1, 3]),
        (Step::Retract, vec![1, 4]),
        (Step::Wait { until: 5 }, vec![1, 5, 5, 0, 0, 0, 0, 0, 0, 0]),
        (Step::Hold(HoldReason::AwaitingCredentials), vec![1, 6, 0]),
        (Step::Hold(HoldReason::Failed), vec![1, 6, 1]),
        (Step::Done, vec![1, 7]),
    ];
    for (step, bytes) in all {
        assert_eq!(encode_step(&step), bytes, "{step:?}");
        assert_eq!(decode_step(&bytes), Ok(step), "{step:?}");
    }
    assert_eq!(decode_step(&[1, 8]), Err(CodecError::UnknownTag));
    assert_eq!(decode_step(&[1, 6, 2]), Err(CodecError::UnknownTag));
}

#[test]
fn every_answer_has_its_tag_byte_and_round_trips() {
    let s = |t: &str| t.to_string();
    let all: [(DestinationAnswer, Vec<u8>); 8] = [
        (
            DestinationAnswer::Accepted { report_id: None },
            vec![1, 0, 0],
        ),
        (
            DestinationAnswer::Accepted {
                report_id: Some(s("R")),
            },
            vec![1, 0, 1, 1, 0, 0, 0, b'R'],
        ),
        (DestinationAnswer::Transient, vec![1, 1]),
        (DestinationAnswer::AuthRefused, vec![1, 2]),
        (
            DestinationAnswer::Invalid(s("d")),
            vec![1, 3, 1, 0, 0, 0, b'd'],
        ),
        (DestinationAnswer::AlreadyFinished, vec![1, 4]),
        (DestinationAnswer::WindowExpired, vec![1, 5]),
        (
            DestinationAnswer::Unknown(s("c")),
            vec![1, 6, 1, 0, 0, 0, b'c'],
        ),
    ];
    for (a, bytes) in all {
        assert_eq!(encode_answer(&a), bytes, "{a:?}");
        assert_eq!(decode_answer(&bytes), Ok(a), "{bytes:?}");
    }
    // Any other tag is Unknown("unknown_tag"): never success.
    assert_eq!(
        decode_answer(&[1, 9]),
        Ok(DestinationAnswer::Unknown("unknown_tag".to_string()))
    );
}

#[test]
fn every_event_has_its_tag_byte_inside_an_applied_message() {
    let s = ReportState::new(0, true);
    // `encode_applied` is the state message (version byte, then the body) followed by the optional
    // event: a flag byte, then the event.
    let state_len = encode_state(&s).len();
    let tail = |e: Option<Event>| encode_applied(&s, &e)[state_len..].to_vec();
    assert_eq!(tail(None), vec![0]);
    let t = |x: &str| x.to_string();
    let cases: [(Event, Vec<u8>); 7] = [
        (Event::AuthRefused, vec![1, 0]),
        (Event::Invalid(t("d")), vec![1, 1, 1, 0, 0, 0, b'd']),
        (Event::WindowExpired, vec![1, 2]),
        (Event::UnknownAnswer(t("c")), vec![1, 3, 1, 0, 0, 0, b'c']),
        (Event::FinishedBeforeRetract, vec![1, 4]),
        (Event::MissingReportId, vec![1, 5]),
        (Event::StepNotValidHere, vec![1, 6]),
    ];
    for (e, want) in cases {
        assert_eq!(tail(Some(e.clone())), want, "{e:?}");
    }
}
