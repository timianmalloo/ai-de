use super::*;
use crate::disposition::{Disposition, tests::Fixture};
use serde_json::{Value, json};
use std::fs;

const DECLARE: &str = "declare 1 3 b1 local-review-v1 proof-unverified | request-producer-evidence";
const ACTOR: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const OTHER_ACTOR: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

struct TestHuman<F = fn() -> io::Result<()>> {
    actor: &'static str,
    prompts: Vec<String>,
    on_prompt: F,
}

impl Default for TestHuman {
    fn default() -> Self {
        Self {
            actor: ACTOR,
            prompts: Vec::new(),
            on_prompt: || Ok(()),
        }
    }
}

impl<F: FnMut() -> io::Result<()>> Human for TestHuman<F> {
    fn actor(&mut self, _: &str) -> io::Result<String> {
        Ok(self.actor.into())
    }

    fn approve(&mut self, title: &str, summary: &str) -> io::Result<()> {
        assert!(summary.contains("revision=3"));
        assert!(summary.contains("Mandatory obligation: mandatory proof"));
        assert!(summary.contains("Implementation acceptance stays blocked"));
        self.prompts.push(title.into());
        (self.on_prompt)()
    }
}

fn save_intent(entries: &EntryStore, notebook: &mut Notebook) {
    let body = template(
        "b1",
        Gap::ProofUnverified,
        "Decide the documented proof gap",
    );
    for command in [
        "new 1".into(),
        format!("insert {}", serde_json::to_string(&body).unwrap()),
        "save".into(),
    ] {
        notebook.handle(entries, &command, &mut io::sink()).unwrap();
    }
}

fn run(
    local: &mut LocalDecision,
    entries: &EntryStore,
    review: &mut Review,
    args: &str,
    human: &mut impl Human,
) -> io::Result<String> {
    local.with_confirmation(
        entries,
        Some(review),
        &args.split_whitespace().collect::<Vec<_>>(),
        human,
    )
}

fn readback(entries: &EntryStore, review: &mut Review) -> String {
    let mut out = Vec::new();
    Disposition::new()
        .handle(entries, Some(review), "list 1", &mut out)
        .unwrap();
    String::from_utf8(out).unwrap()
}

fn events(entries: &EntryStore) -> Vec<(u64, Value)> {
    entries.history().read(Stream::Disposition).unwrap()
}

#[test]
fn two_deliberate_actions_append_distinct_facts_and_survive_reopen_for_inspection() {
    let fixture = Fixture::new();
    let entries = fixture.entries();
    save_intent(&entries, &mut Notebook::new());
    let mut review = fixture.review();
    let mut local = LocalDecision::default();
    let mut human = TestHuman::default();
    let preview = run(&mut local, &entries, &mut review, DECLARE, &mut human).unwrap();
    assert!(preview.contains("LOCAL REVIEW DECISION PREVIEW"));
    assert!(events(&entries).is_empty());
    let confirmed = run(
        &mut local,
        &entries,
        &mut review,
        "confirm-decision",
        &mut human,
    )
    .unwrap();
    assert!(
        confirmed.contains("seq=4") && confirmed.contains("local-review-deliverable=unaccepted"),
        "{confirmed}"
    );
    assert_eq!(events(&entries).len(), 1);
    let accepted = run(
        &mut local,
        &entries,
        &mut review,
        "accept-decision 4",
        &mut human,
    )
    .unwrap();
    assert!(
        accepted.contains("seq=5 decision=4 work=1 revision=3") && accepted.contains(LIMITS),
        "{accepted}"
    );
    assert_eq!(
        human.prompts,
        [
            "Record local review decision",
            "Accept local review decision"
        ]
    );

    let ledger = events(&entries);
    let declaration = &ledger[0].1["fact"]["decision"]["declaration"];
    let binding = &declaration["binding"];
    assert_eq!(declaration["reason"], "proof-unverified");
    assert_eq!(declaration["followup"], "request-producer-evidence");
    assert_eq!(
        declaration["revision_digest"],
        hash(
            template(
                "b1",
                Gap::ProofUnverified,
                "Decide the documented proof gap"
            )
            .as_bytes()
        )
    );
    assert_eq!(
        binding["workspace"],
        hash(entries.workspace().as_os_str().as_encoded_bytes())
    );
    assert_eq!(
        binding["basis"],
        hash(&fs::read(fixture.root.join("evidence/b1.json")).unwrap())
    );
    assert_eq!(binding["obligation"], hash(b"mandatory proof"));
    assert_eq!(binding["policy"], POLICY);
    assert_eq!(ledger[1].1["fact"]["actor"], ACTOR);
    assert_eq!(ledger[1].1["fact"]["decision_seq"], 4);
    assert!(valid_interval(
        ledger[0].1["fact"]["decision"]["confirmed_at"]
            .as_u64()
            .unwrap(),
        ledger[1].1["fact"]["accepted_at"].as_u64().unwrap()
    ));
    let persisted = format!("{ledger:?}");
    for private in [
        "Decide the documented proof gap",
        "mandatory proof",
        "aide-disposition-",
    ] {
        assert!(!persisted.contains(private), "{persisted}");
    }

    drop(entries);
    let reopened = EntryStore::open(&fixture.root.join("entries"), &fixture.root).unwrap();
    let listed = readback(&reopened, &mut review);
    for expected in [
        "currentness=current",
        "proof-unverified",
        "request-producer-evidence",
        "accepted-at-recording",
        "acceptance=blocked",
    ] {
        assert!(listed.contains(expected), "{listed}");
    }
    assert_eq!(
        run(
            &mut LocalDecision::default(),
            &reopened,
            &mut review,
            "accept-decision 4",
            &mut human
        )
        .unwrap_err()
        .to_string(),
        "DISPOSITION_LOCAL_NO_RECEIPT"
    );
    assert_eq!(
        run(&mut local, &reopened, &mut review, DECLARE, &mut human)
            .unwrap_err()
            .to_string(),
        "DISPOSITION_LOCAL_CONFLICT"
    );
    fs::write(fixture.root.join("source"), "new source").unwrap();
    let listed = readback(&reopened, &mut review);
    assert!(
        listed.contains("currentness=baseline-no-longer-verified")
            && listed.contains("accepted-at-recording"),
        "{listed}"
    );
    assert_eq!(events(&reopened), ledger);
}

#[test]
fn decline_expiry_and_actor_change_cannot_accept() {
    let fixture = Fixture::new();
    let entries = fixture.entries();
    save_intent(&entries, &mut Notebook::new());
    let mut review = fixture.review();
    let mut local = LocalDecision::default();
    let mut human = TestHuman::default();
    run(&mut local, &entries, &mut review, DECLARE, &mut human).unwrap();
    local.pending.as_mut().unwrap().0 = Instant::now() - WINDOW;
    let refusal = run(
        &mut local,
        &entries,
        &mut review,
        "confirm-decision",
        &mut human,
    )
    .unwrap_err();
    assert_eq!(refusal.to_string(), "DISPOSITION_LOCAL_EXPIRED");
    assert!(human.prompts.is_empty());
    run(&mut local, &entries, &mut review, DECLARE, &mut human).unwrap();
    let mut decline: TestHuman = TestHuman {
        on_prompt: || Err(err("DISPOSITION_LOCAL_DECLINED")),
        ..TestHuman::default()
    };
    assert_eq!(
        run(
            &mut local,
            &entries,
            &mut review,
            "confirm-decision",
            &mut decline
        )
        .unwrap_err()
        .to_string(),
        "DISPOSITION_LOCAL_DECLINED"
    );
    assert!(events(&entries).is_empty());
    run(&mut local, &entries, &mut review, DECLARE, &mut human).unwrap();
    run(
        &mut local,
        &entries,
        &mut review,
        "confirm-decision",
        &mut human,
    )
    .unwrap();
    let mut different_actor = TestHuman {
        actor: OTHER_ACTOR,
        ..TestHuman::default()
    };
    assert_eq!(
        run(
            &mut local,
            &entries,
            &mut review,
            "accept-decision 4",
            &mut different_actor
        )
        .unwrap_err()
        .to_string(),
        "DISPOSITION_LOCAL_ACTOR_CHANGED"
    );
    assert!(different_actor.prompts.is_empty());
    assert_eq!(events(&entries).len(), 1);
}

#[test]
fn changes_during_each_confirmation_refuse_without_appending() {
    let fixture = Fixture::new();
    let entries = fixture.entries();
    let mut notebook = Notebook::new();
    save_intent(&entries, &mut notebook);
    let mut review = fixture.review();
    let mut local = LocalDecision::default();
    let mut human = TestHuman::default();
    run(&mut local, &entries, &mut review, DECLARE, &mut human).unwrap();
    let mut source_changes = TestHuman {
        actor: ACTOR,
        prompts: Vec::new(),
        on_prompt: || fs::write(fixture.root.join("source"), "new input"),
    };
    assert_eq!(
        run(
            &mut local,
            &entries,
            &mut review,
            "confirm-decision",
            &mut source_changes
        )
        .unwrap_err()
        .to_string(),
        "DISPOSITION_STALE"
    );
    assert!(events(&entries).is_empty());

    fs::write(fixture.root.join("source"), "original").unwrap();
    run(&mut local, &entries, &mut review, DECLARE, &mut human).unwrap();
    run(
        &mut local,
        &entries,
        &mut review,
        "confirm-decision",
        &mut human,
    )
    .unwrap();
    let mut intent_changes = TestHuman {
        actor: ACTOR,
        prompts: Vec::new(),
        on_prompt: || {
            notebook.handle(&entries, "line Another instruction", &mut io::sink())?;
            notebook.handle(&entries, "save", &mut io::sink())
        },
    };
    assert_eq!(
        run(
            &mut local,
            &entries,
            &mut review,
            "accept-decision 4",
            &mut intent_changes
        )
        .unwrap_err()
        .to_string(),
        "DISPOSITION_LOCAL_REVISION_STALE"
    );
    assert_eq!(events(&entries).len(), 1);
    let listed = readback(&entries, &mut review);
    assert!(
        listed.contains("currentness=historical")
            && listed.contains("local-review-deliverable=unaccepted"),
        "{listed}"
    );
}

#[test]
fn confirmation_rechecks_the_work_obligation_before_prompting() {
    use crate::entries::EntryKind;

    let fixture = Fixture::new();
    let entries = fixture.entries();
    save_intent(&entries, &mut Notebook::new());
    let mut review = fixture.review();
    let mut local = LocalDecision::default();
    let mut human = TestHuman::default();
    run(&mut local, &entries, &mut review, DECLARE, &mut human).unwrap();

    let mut other = EntryStore::open(&fixture.root.join("other-entries"), &fixture.root).unwrap();
    other
        .save(
            1,
            EntryKind::Work,
            "deliver",
            Some("a different obligation"),
        )
        .unwrap();
    other
        .save(2, EntryKind::Investigation, "investigate", None)
        .unwrap();
    save_intent(&other, &mut Notebook::new());
    let refusal = run(
        &mut local,
        &other,
        &mut review,
        "confirm-decision",
        &mut human,
    )
    .unwrap_err();
    assert_eq!(refusal.to_string(), "DISPOSITION_BINDING_CHANGED");
    assert!(human.prompts.is_empty());
    assert!(events(&other).is_empty());
}

fn append_prior(entries: &EntryStore, review: &mut Review, kind: &str) {
    let binding = bind(entries, Some(review), 1, "b1").unwrap();
    entries
        .history()
        .append(
            Stream::Disposition,
            &json!({
                "version": 1, "binding": binding, "kind": kind, "actor": ACTOR,
                "reason_digest": hash(b"proof gap"), "followup_digest": hash(b"obtain proof")
            }),
        )
        .unwrap();
}

#[test]
fn hold_and_defer_are_current_contradictions_and_never_close_the_gap() {
    for kind in ["HOLD", "DEFER"] {
        let fixture = Fixture::new();
        let entries = fixture.entries();
        save_intent(&entries, &mut Notebook::new());
        let mut review = fixture.review();
        let mut local = LocalDecision::default();
        let mut human = TestHuman::default();
        run(&mut local, &entries, &mut review, DECLARE, &mut human).unwrap();
        if kind == "DEFER" {
            run(
                &mut local,
                &entries,
                &mut review,
                "confirm-decision",
                &mut human,
            )
            .unwrap();
        }
        append_prior(&entries, &mut review, kind);
        let command = if kind == "HOLD" {
            "confirm-decision"
        } else {
            "accept-decision 4"
        };
        assert_eq!(
            run(&mut local, &entries, &mut review, command, &mut human)
                .unwrap_err()
                .to_string(),
            "DISPOSITION_LOCAL_CONFLICT"
        );
        let listed = readback(&entries, &mut review);
        assert!(
            listed.contains(kind)
                && listed.contains("acceptance=blocked")
                && !listed.contains("accepted-at-recording"),
            "{listed}"
        );
    }
}

#[test]
fn mismatched_and_unknown_history_is_refused_on_replay() {
    for (path, bad) in [
        ("/version", json!(3)),
        (
            "/fact/decision/declaration/binding/policy",
            json!("unknown-v1"),
        ),
        (
            "/fact/decision/declaration/binding/workspace",
            json!(OTHER_ACTOR),
        ),
        (
            "/fact/decision/declaration/binding/obligation",
            json!(OTHER_ACTOR),
        ),
        (
            "/fact/decision/declaration/revision_digest",
            json!(OTHER_ACTOR),
        ),
        (
            "/fact/decision/declaration/reason",
            json!("model-says-done"),
        ),
        ("/fact/decision/confirmed_at", json!(0)),
        ("/fact/decision/actor", json!("owner")),
        ("/fact/decision/declaration/revision", json!(2)),
        ("/fact", json!("unexpected payload")),
        ("/unrecognized", json!(true)),
    ] {
        let fixture = Fixture::new();
        let entries = fixture.entries();
        save_intent(&entries, &mut Notebook::new());
        let mut review = fixture.review();
        let mut local = LocalDecision::default();
        run(
            &mut local,
            &entries,
            &mut review,
            DECLARE,
            &mut TestHuman::default(),
        )
        .unwrap();
        let (_, Pending::Declaration(declaration)) = local.pending.take().unwrap() else {
            panic!("missing declaration")
        };
        let mut value = serde_json::to_value(Event {
            version: 2,
            fact: Fact::Decision {
                decision: Decision {
                    declaration,
                    actor: ACTOR.into(),
                    confirmed_at: 123,
                },
            },
        })
        .unwrap();
        if path == "/unrecognized" {
            value["unrecognized"] = bad;
        } else {
            *value.pointer_mut(path).unwrap() = bad;
        }
        entries
            .history()
            .append(Stream::Disposition, &value)
            .unwrap();
        let listed = readback(&entries, &mut review);
        assert!(
            listed.contains("REFUSED disposition:")
                && !listed.contains("kind=local-review-decision"),
            "{path}: {listed}"
        );
    }
}

#[test]
fn acceptance_replay_requires_one_current_same_actor_link_within_the_policy_window() {
    for (decision_seq, actor, offset, duplicate) in [
        (5, ACTOR, 0, false),
        (4, OTHER_ACTOR, 0, false),
        (4, ACTOR, WINDOW.as_secs(), false),
        (4, ACTOR, 0, true),
    ] {
        let fixture = Fixture::new();
        let entries = fixture.entries();
        save_intent(&entries, &mut Notebook::new());
        let mut review = fixture.review();
        let mut local = LocalDecision::default();
        let mut human = TestHuman::default();
        run(&mut local, &entries, &mut review, DECLARE, &mut human).unwrap();
        run(
            &mut local,
            &entries,
            &mut review,
            "confirm-decision",
            &mut human,
        )
        .unwrap();
        let time = events(&entries)[0].1["fact"]["decision"]["confirmed_at"]
            .as_u64()
            .unwrap();
        if duplicate {
            run(
                &mut local,
                &entries,
                &mut review,
                "accept-decision 4",
                &mut human,
            )
            .unwrap();
        }
        append(
            &entries,
            Fact::Acceptance {
                decision_seq,
                actor: actor.into(),
                accepted_at: time + offset,
            },
        )
        .unwrap();
        let listed = readback(&entries, &mut review);
        assert!(
            listed.contains("DISPOSITION_HISTORY_MISMATCH")
                && !listed.contains("accepted-at-recording"),
            "{listed}"
        );
    }
}

#[test]
fn failed_acceptance_append_consumes_the_live_receipt() {
    let fixture = Fixture::new();
    let entries = fixture.entries();
    save_intent(&entries, &mut Notebook::new());
    let mut review = fixture.review();
    let mut local = LocalDecision::default();
    let mut human = TestHuman::default();
    run(&mut local, &entries, &mut review, DECLARE, &mut human).unwrap();
    run(
        &mut local,
        &entries,
        &mut review,
        "confirm-decision",
        &mut human,
    )
    .unwrap();
    let pending = fixture.root.join("entries/pending");
    fs::create_dir(&pending).unwrap();
    assert!(
        run(
            &mut local,
            &entries,
            &mut review,
            "accept-decision 4",
            &mut human
        )
        .is_err()
    );
    fs::remove_dir(&pending).unwrap();
    assert_eq!(
        run(
            &mut local,
            &entries,
            &mut review,
            "accept-decision 4",
            &mut human
        )
        .unwrap_err()
        .to_string(),
        "DISPOSITION_LOCAL_NO_RECEIPT"
    );
    let listed = readback(&entries, &mut review);
    assert!(
        listed.contains("local-review-deliverable=unaccepted")
            && !listed.contains("accepted-at-recording"),
        "{listed}"
    );
    assert_eq!(events(&entries).len(), 1);
}
