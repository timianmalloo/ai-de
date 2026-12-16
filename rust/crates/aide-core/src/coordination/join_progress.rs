#[derive(Clone, Debug, Eq, PartialEq)]
pub struct JoinScope {
    pub workspace: String,
    pub session: String,
    pub attempt: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TickInterval {
    pub first: u64,
    pub last: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProjectionQuery {
    pub scope: JoinScope,
    pub as_of_tick: u64,
    pub comparable_ticks: TickInterval,
    pub heartbeat_freshness_bound: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Observation<T> {
    pub scope: JoinScope,
    pub observed_at_tick: u64,
    pub value: Option<T>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SnapshotCompleteness {
    Complete,
    Incomplete,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CompletedSteps {
    pub ids: Vec<String>,
    pub completeness: SnapshotCompleteness,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum JoinProgress {
    Unread,
    NoNewStep,
    Advanced,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HeartbeatState {
    Fresh,
    Stale,
    Missing,
    Unread,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RecordedRunOutcome {
    Succeeded,
    Failed,
    Cancelled,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RunOutcomeRead {
    NoRecordedOutcome,
    Recorded(RecordedRunOutcome),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RunOutcome {
    Succeeded,
    Failed,
    Cancelled,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OutcomeState {
    Unread,
    NoRecordedOutcome,
    Run(RunOutcome),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct JoinProjection {
    pub heartbeat: HeartbeatState,
    pub progress: JoinProgress,
    pub outcome: OutcomeState,
}

pub fn project_join(
    query: &ProjectionQuery,
    heartbeat: Option<&Observation<()>>,
    prior: Option<&Observation<CompletedSteps>>,
    current: Option<&Observation<CompletedSteps>>,
    outcome: Option<&Observation<RunOutcomeRead>>,
) -> JoinProjection {
    JoinProjection {
        heartbeat: project_heartbeat(query, heartbeat),
        progress: project_join_progress(query, prior, current),
        outcome: project_run_outcome(query, outcome),
    }
}

pub fn project_heartbeat(
    query: &ProjectionQuery,
    heartbeat: Option<&Observation<()>>,
) -> HeartbeatState {
    let Some(heartbeat) = heartbeat else {
        return HeartbeatState::Missing;
    };
    if heartbeat.scope != query.scope
        || heartbeat.observed_at_tick > query.as_of_tick
        || heartbeat.value.is_none()
    {
        return HeartbeatState::Unread;
    }

    if query.as_of_tick.saturating_sub(heartbeat.observed_at_tick)
        <= query.heartbeat_freshness_bound
    {
        HeartbeatState::Fresh
    } else {
        HeartbeatState::Stale
    }
}

pub fn project_join_progress(
    query: &ProjectionQuery,
    prior: Option<&Observation<CompletedSteps>>,
    current: Option<&Observation<CompletedSteps>>,
) -> JoinProgress {
    let (Some(prior), Some(current)) = (prior, current) else {
        return JoinProgress::Unread;
    };
    if query.comparable_ticks.first >= query.comparable_ticks.last
        || !observation_is_comparable(query, prior)
        || !observation_is_comparable(query, current)
        || prior.observed_at_tick >= current.observed_at_tick
    {
        return JoinProgress::Unread;
    }

    let (Some(prior_steps), Some(current_steps)) = (&prior.value, &current.value) else {
        return JoinProgress::Unread;
    };
    if prior_steps.completeness != SnapshotCompleteness::Complete
        || current_steps.completeness != SnapshotCompleteness::Complete
    {
        return JoinProgress::Unread;
    }

    if prior_steps
        .ids
        .iter()
        .any(|prior_id| !current_steps.ids.contains(prior_id))
    {
        return JoinProgress::Unread;
    }
    if current_steps
        .ids
        .iter()
        .any(|current_id| !prior_steps.ids.contains(current_id))
    {
        JoinProgress::Advanced
    } else {
        JoinProgress::NoNewStep
    }
}

pub fn project_run_outcome(
    query: &ProjectionQuery,
    outcome: Option<&Observation<RunOutcomeRead>>,
) -> OutcomeState {
    let Some(outcome) = outcome else {
        return OutcomeState::Unread;
    };
    if outcome.scope != query.scope || outcome.observed_at_tick > query.as_of_tick {
        return OutcomeState::Unread;
    }

    match outcome.value {
        None => OutcomeState::Unread,
        Some(RunOutcomeRead::NoRecordedOutcome) => OutcomeState::NoRecordedOutcome,
        Some(RunOutcomeRead::Recorded(RecordedRunOutcome::Succeeded)) => {
            OutcomeState::Run(RunOutcome::Succeeded)
        }
        Some(RunOutcomeRead::Recorded(RecordedRunOutcome::Failed)) => {
            OutcomeState::Run(RunOutcome::Failed)
        }
        Some(RunOutcomeRead::Recorded(RecordedRunOutcome::Cancelled)) => {
            OutcomeState::Run(RunOutcome::Cancelled)
        }
    }
}

fn observation_is_comparable<T>(query: &ProjectionQuery, observation: &Observation<T>) -> bool {
    observation.scope == query.scope
        && observation.observed_at_tick <= query.as_of_tick
        && observation.observed_at_tick >= query.comparable_ticks.first
        && observation.observed_at_tick <= query.comparable_ticks.last
}
