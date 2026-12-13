//! Known answers for the admission decision (sleep::decide), D26 on #3.
use autosense_pipeline::gate::Verdict;
use autosense_pipeline::redundancy::Redundancy;
use autosense_pipeline::sleep::decide;

fn red(against: &str, verdict: &str) -> Redundancy {
    Redundancy {
        against: against.into(),
        statistic: "spearman of pair-similarity readings".into(),
        spearman_abs: Some(0.01),
        spearman_lower: Some(0.0),
        spearman_upper: Some(1.0),
        spearman_n: 2000,
        interval: String::new(),
        groups: 554,
        centroid_nmi: Some(0.05),
        nmi_bins: 32,
        nmi_n: 2000,
        monotone_twin: false,
        verdict: verdict.into(),
        rho_max: 0.6,
    }
}

const ADMIT: (Verdict, &str) = (Verdict::Admitted, "lower bound 0.70 >= 0.05");
const LOW: (Verdict, &str) = (Verdict::NotAdmitted, "LOW_SIGNAL");
const WIDE: (Verdict, &str) = (Verdict::Underpowered, "straddles");

#[test]
fn unresolved_does_not_refuse_a_certified_conditional_gain() {
    // v4 arm3a: entry_kind, redundancy against doctest [0, 1], admitted on outcome conditional on doctest.
    let (v, why) = decide(&[red("doctest", "UNRESOLVED")], &["outcome".into()], ADMIT, LOW);
    assert_eq!(v, Verdict::Admitted, "{why}");
    assert!(why.contains("UNRESOLVED against doctest") && why.contains("D26"), "{why}");
}

#[test]
fn redundant_still_refuses() {
    let (v, why) = decide(&[red("doctest", "UNRESOLVED"), red("site_kind", "REDUNDANT")], &["outcome".into()], ADMIT, ADMIT);
    assert_eq!(v, Verdict::NotAdmitted);
    assert!(why.starts_with("REDUNDANT with site_kind"), "{why}");
}

#[test]
fn unresolved_without_an_admitted_anchor_is_underpowered() {
    let (v, why) = decide(&[red("doctest", "UNRESOLVED")], &[], WIDE, LOW);
    assert_eq!(v, Verdict::Underpowered);
    assert_eq!(why, "redundancy interval spans rho_max");
}

#[test]
fn distinct_and_admitted_reads_as_before() {
    let (v, why) = decide(&[red("doctest", "DISTINCT")], &["outcome".into()], ADMIT, LOW);
    assert_eq!((v, why.as_str()), (Verdict::Admitted, "admitted on: outcome"));
}

#[test]
fn nothing_admitted_nothing_unresolved() {
    assert_eq!(decide(&[], &[], LOW, LOW).0, Verdict::NotAdmitted);
    assert_eq!(decide(&[], &[], (Verdict::ControlFailed, "x"), LOW).0, Verdict::ControlFailed);
    assert_eq!(decide(&[], &[], WIDE, LOW).0, Verdict::Underpowered);
}
