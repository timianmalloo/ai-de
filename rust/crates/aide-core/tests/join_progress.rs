use aide_core::coordination::join_progress::{
    CompletedSteps, HeartbeatState, JoinProgress, JoinScope, Observation, OutcomeState,
    ProjectionQuery, RecordedRunOutcome, RunOutcome, RunOutcomeRead, SnapshotCompleteness,
    TickInterval, project_join,
};

fn scope() -> JoinScope {
    JoinScope {
        workspace: "workspace-7".to_owned(),
        session: "session-11".to_owned(),
        attempt: "attempt-3".to_owned(),
    }
}

fn query() -> ProjectionQuery {
    ProjectionQuery {
        scope: scope(),
        as_of_tick: 30,
        comparable_ticks: TickInterval { first: 5, last: 29 },
        heartbeat_freshness_bound: 5,
    }
}

fn observation<T>(observed_at_tick: u64, value: Option<T>) -> Observation<T> {
    Observation {
        scope: scope(),
        observed_at_tick,
        value,
    }
}

fn steps(ids: &[&str], completeness: SnapshotCompleteness) -> CompletedSteps {
    CompletedSteps {
        ids: ids.iter().map(|id| (*id).to_owned()).collect(),
        completeness,
    }
}

fn unchanged_inputs() -> (
    Observation<CompletedSteps>,
    Observation<CompletedSteps>,
    Observation<()>,
    Observation<RunOutcomeRead>,
) {
    let prior = observation(10, Some(steps(&["step-a"], SnapshotCompleteness::Complete)));
    let current = observation(20, Some(steps(&["step-a"], SnapshotCompleteness::Complete)));
    let heartbeat = observation(26, Some(()));
    let outcome = observation(27, Some(RunOutcomeRead::NoRecordedOutcome));
    (prior, current, heartbeat, outcome)
}

#[test]
fn composite_projection_preserves_independent_dimensions() {
    let (prior, current, fresh, outcome) = unchanged_inputs();
    let baseline = project_join(
        &query(),
        Some(&fresh),
        Some(&prior),
        Some(&current),
        Some(&outcome),
    );
    assert_eq!(
        (baseline.heartbeat, baseline.progress, baseline.outcome,),
        (
            HeartbeatState::Fresh,
            JoinProgress::NoNewStep,
            OutcomeState::NoRecordedOutcome,
        )
    );

    let stale = observation(12, Some(()));
    let stale_view = project_join(
        &query(),
        Some(&stale),
        Some(&prior),
        Some(&current),
        Some(&outcome),
    );
    assert_eq!(stale_view.heartbeat, HeartbeatState::Stale);
    assert_eq!(stale_view.progress, baseline.progress);
    assert_eq!(stale_view.outcome, baseline.outcome);

    let advanced = observation(
        21,
        Some(steps(&["step-a", "step-b"], SnapshotCompleteness::Complete)),
    );
    let advanced_view = project_join(
        &query(),
        Some(&fresh),
        Some(&prior),
        Some(&advanced),
        Some(&outcome),
    );
    assert_eq!(advanced_view.heartbeat, baseline.heartbeat);
    assert_eq!(advanced_view.progress, JoinProgress::Advanced);
    assert_eq!(advanced_view.outcome, baseline.outcome);

    let unread = observation::<CompletedSteps>(20, None);
    let unread_view = project_join(
        &query(),
        Some(&fresh),
        Some(&prior),
        Some(&unread),
        Some(&outcome),
    );
    assert_eq!(unread_view.heartbeat, baseline.heartbeat);
    assert_eq!(unread_view.progress, JoinProgress::Unread);
    assert_eq!(unread_view.outcome, baseline.outcome);
}

#[test]
fn unread_and_missing_inputs_do_not_become_terminal() {
    let (prior, current, heartbeat, outcome) = unchanged_inputs();
    let missing_heartbeat =
        project_join(&query(), None, Some(&prior), Some(&current), Some(&outcome));
    assert_eq!(
        (
            missing_heartbeat.heartbeat,
            missing_heartbeat.progress,
            missing_heartbeat.outcome,
        ),
        (
            HeartbeatState::Missing,
            JoinProgress::NoNewStep,
            OutcomeState::NoRecordedOutcome,
        )
    );

    let unread_progress = project_join(
        &query(),
        Some(&heartbeat),
        Some(&prior),
        None,
        Some(&outcome),
    );
    assert_eq!(unread_progress.progress, JoinProgress::Unread);
    let unread_outcome = project_join(
        &query(),
        Some(&heartbeat),
        Some(&prior),
        Some(&current),
        None,
    );
    assert_eq!(unread_outcome.outcome, OutcomeState::Unread);
}

#[test]
fn existing_completion_reobserved_is_not_progress() {
    let prior = observation(
        9,
        Some(steps(&["step-a", "step-b"], SnapshotCompleteness::Complete)),
    );
    let current = observation(
        22,
        Some(steps(&["step-b", "step-a"], SnapshotCompleteness::Complete)),
    );

    let (_, _, heartbeat, outcome) = unchanged_inputs();
    assert_eq!(
        project_join(
            &query(),
            Some(&heartbeat),
            Some(&prior),
            Some(&current),
            Some(&outcome),
        )
        .progress,
        JoinProgress::NoNewStep,
    );
}

#[test]
fn scope_or_time_incomparability_never_advances() {
    let prior = observation(10, Some(steps(&["step-a"], SnapshotCompleteness::Complete)));
    let mut foreign = observation(
        23,
        Some(steps(&["step-a", "step-b"], SnapshotCompleteness::Complete)),
    );
    foreign.scope.attempt = "attempt-4".to_owned();
    let (_, _, heartbeat, outcome) = unchanged_inputs();
    assert_eq!(
        project_join(
            &query(),
            Some(&heartbeat),
            Some(&prior),
            Some(&foreign),
            Some(&outcome),
        )
        .progress,
        JoinProgress::Unread
    );

    let equal_time = observation(
        10,
        Some(steps(&["step-a", "step-b"], SnapshotCompleteness::Complete)),
    );
    assert_eq!(
        project_join(
            &query(),
            Some(&heartbeat),
            Some(&prior),
            Some(&equal_time),
            Some(&outcome),
        )
        .progress,
        JoinProgress::Unread
    );

    let outside = observation(
        31,
        Some(steps(&["step-a", "step-b"], SnapshotCompleteness::Complete)),
    );
    assert_eq!(
        project_join(
            &query(),
            Some(&heartbeat),
            Some(&prior),
            Some(&outside),
            Some(&outcome),
        )
        .progress,
        JoinProgress::Unread
    );
}

#[test]
fn explicit_incomplete_history_stays_unread() {
    let prior = observation(11, Some(steps(&["step-a"], SnapshotCompleteness::Complete)));
    let current = observation(
        24,
        Some(steps(&["step-b"], SnapshotCompleteness::Incomplete)),
    );

    let (_, _, heartbeat, outcome) = unchanged_inputs();
    assert_eq!(
        project_join(
            &query(),
            Some(&heartbeat),
            Some(&prior),
            Some(&current),
            Some(&outcome),
        )
        .progress,
        JoinProgress::Unread
    );
}

#[test]
fn outcomes_are_independent_and_must_be_same_scope_and_nonfuture() {
    let prior = observation(7, Some(steps(&["step-a"], SnapshotCompleteness::Complete)));
    let current = observation(
        25,
        Some(steps(&["step-a", "step-b"], SnapshotCompleteness::Complete)),
    );
    let (_, _, heartbeat, _) = unchanged_inputs();
    let succeeded = observation(
        28,
        Some(RunOutcomeRead::Recorded(RecordedRunOutcome::Succeeded)),
    );
    assert_eq!(
        project_join(
            &query(),
            Some(&heartbeat),
            Some(&prior),
            Some(&current),
            Some(&succeeded),
        )
        .outcome,
        OutcomeState::Run(RunOutcome::Succeeded)
    );

    let mut foreign = observation(
        28,
        Some(RunOutcomeRead::Recorded(RecordedRunOutcome::Failed)),
    );
    foreign.scope.workspace = "workspace-8".to_owned();
    assert_eq!(
        project_join(
            &query(),
            Some(&heartbeat),
            Some(&prior),
            Some(&current),
            Some(&foreign),
        )
        .outcome,
        OutcomeState::Unread
    );

    let future = observation(
        31,
        Some(RunOutcomeRead::Recorded(RecordedRunOutcome::Failed)),
    );
    assert_eq!(
        project_join(
            &query(),
            Some(&heartbeat),
            Some(&prior),
            Some(&current),
            Some(&future),
        )
        .outcome,
        OutcomeState::Unread
    );
}
