//! How a session's state moves on each event, through the public surface of
//! the harness library, as the diagram of vision harness-nexus 1.3.0 draws it.

use harness::{Event, Failure, Flow, State, Tokens, WorkId};

fn work(id: &str) -> WorkId {
    WorkId(id.to_string())
}

fn every_event() -> Vec<Event> {
    vec![
        Event::PromptSubmitted,
        Event::ToolUsed,
        Event::PermissionAsked,
        Event::WorkStarted(work("b1")),
        Event::WorkEnded(work("b1")),
        Event::TurnEnded,
        Event::Interrupted,
        Event::Failed(Failure("x".into())),
        Event::ContextSize(Tokens(10)),
    ]
}

#[test]
fn a_dry_session_works_once_a_prompt_is_submitted() {
    let mut in_flight = Vec::new();
    assert_eq!(
        State::Dry.after(&Event::PromptSubmitted, &mut in_flight),
        State::Flowing(Flow::Working)
    );
}

#[test]
fn a_turn_that_ends_rests_or_waits_on_its_work_in_flight() {
    let working = State::Flowing(Flow::Working);
    let mut in_flight = Vec::new();
    for ending in [
        Event::TurnEnded,
        Event::Interrupted,
        Event::Failed(Failure("x".into())),
    ] {
        assert_eq!(
            working.after(&ending, &mut in_flight),
            State::Flowing(Flow::Rested)
        );
    }
    let started = working.after(&Event::WorkStarted(work("b1")), &mut in_flight);
    assert_eq!(started, working);
    let waiting = started.after(&Event::TurnEnded, &mut in_flight);
    assert_eq!(waiting, State::Flowing(Flow::Waiting));
    assert_eq!(
        waiting.after(&Event::PromptSubmitted, &mut in_flight.clone()),
        State::Flowing(Flow::Working)
    );
    assert_eq!(
        waiting.after(&Event::WorkEnded(work("b1")), &mut in_flight),
        State::Flowing(Flow::Rested)
    );
    assert!(in_flight.is_empty());
}

#[test]
fn a_waiting_session_rests_only_when_the_last_work_ends() {
    let mut in_flight = vec![work("b1"), work("b2")];
    let waiting = State::Flowing(Flow::Waiting);
    let after_one = waiting.after(&Event::WorkEnded(work("b1")), &mut in_flight);
    assert_eq!(after_one, waiting);
    assert_eq!(
        after_one.after(&Event::WorkEnded(work("b2")), &mut in_flight),
        State::Flowing(Flow::Rested)
    );
}

#[test]
fn a_blocked_session_works_again_when_the_permission_is_given() {
    let mut in_flight = Vec::new();
    let blocked = State::Flowing(Flow::Working).after(&Event::PermissionAsked, &mut in_flight);
    assert_eq!(blocked, State::Flowing(Flow::Blocked));
    assert_eq!(
        blocked.after(&Event::ToolUsed, &mut in_flight),
        State::Flowing(Flow::Working)
    );
}

#[test]
fn a_context_size_moves_no_state() {
    let mut in_flight = Vec::new();
    assert_eq!(
        State::Dry.after(&Event::ContextSize(Tokens(10)), &mut in_flight),
        State::Dry
    );
}

#[test]
fn a_harness_that_goes_down_rests_its_session_and_drops_its_work() {
    for flow in [Flow::Working, Flow::Waiting, Flow::Blocked, Flow::Rested] {
        let mut in_flight = vec![work("b1")];
        assert_eq!(
            State::Flowing(flow).down(&mut in_flight),
            State::Flowing(Flow::Rested)
        );
        assert!(in_flight.is_empty());
    }
    assert_eq!(State::Dry.down(&mut Vec::new()), State::Dry);
}

#[test]
fn only_a_rested_or_dry_session_is_reset_at_once() {
    assert!(State::Dry.resettable());
    assert!(State::Flowing(Flow::Rested).resettable());
    assert!(!State::Flowing(Flow::Working).resettable());
    assert!(!State::Flowing(Flow::Waiting).resettable());
}

#[test]
fn an_ended_session_stays_ended_under_every_event() {
    for event in every_event() {
        let mut in_flight = Vec::new();
        assert_eq!(
            State::Ended.after(&event, &mut in_flight),
            State::Ended,
            "{event:?}"
        );
    }
}

#[test]
fn a_dry_session_stays_dry_under_the_events_the_diagram_gives_it_no_edge_for() {
    for event in [
        Event::TurnEnded,
        Event::ToolUsed,
        Event::PermissionAsked,
        Event::WorkEnded(work("b1")),
    ] {
        let mut in_flight = Vec::new();
        assert_eq!(
            State::Dry.after(&event, &mut in_flight),
            State::Dry,
            "{event:?}"
        );
    }
}

#[test]
fn a_rested_session_stays_rested_under_a_permission_asked_or_a_tool_used() {
    for event in [Event::PermissionAsked, Event::ToolUsed] {
        let mut in_flight = Vec::new();
        assert_eq!(
            State::Flowing(Flow::Rested).after(&event, &mut in_flight),
            State::Flowing(Flow::Rested),
            "{event:?}"
        );
    }
}

#[test]
fn a_waiting_session_works_again_when_a_prompt_is_submitted() {
    let mut in_flight = vec![work("b1")];
    assert_eq!(
        State::Flowing(Flow::Waiting).after(&Event::PromptSubmitted, &mut in_flight),
        State::Flowing(Flow::Working)
    );
}

#[test]
fn a_harness_that_goes_down_rests_a_working_waiting_or_blocked_session_and_leaves_dry_and_ended() {
    for flow in [Flow::Working, Flow::Waiting, Flow::Blocked] {
        let mut in_flight = vec![work("b1"), work("b2")];
        assert_eq!(
            State::Flowing(flow).down(&mut in_flight),
            State::Flowing(Flow::Rested)
        );
        assert!(in_flight.is_empty());
    }
    for state in [State::Dry, State::Ended] {
        let mut in_flight = vec![work("b1")];
        assert_eq!(state.down(&mut in_flight), state);
        assert!(in_flight.is_empty());
    }
}

fn turn_endings() -> [Event; 3] {
    [
        Event::TurnEnded,
        Event::Interrupted,
        Event::Failed(Failure("x".into())),
    ]
}

#[test]
fn a_blocked_session_whose_turn_ends_rests_when_nothing_is_in_flight() {
    for ending in turn_endings() {
        let mut in_flight = Vec::new();
        assert_eq!(
            State::Flowing(Flow::Blocked).after(&ending, &mut in_flight),
            State::Flowing(Flow::Rested),
            "{ending:?}"
        );
        assert!(in_flight.is_empty());
    }
}

#[test]
fn a_blocked_session_whose_turn_ends_waits_when_work_is_in_flight() {
    for ending in turn_endings() {
        let mut in_flight = vec![work("b1")];
        assert_eq!(
            State::Flowing(Flow::Blocked).after(&ending, &mut in_flight),
            State::Flowing(Flow::Waiting),
            "{ending:?}"
        );
        assert_eq!(in_flight, vec![work("b1")]);
    }
}

#[test]
fn a_waiting_session_stays_waiting_when_interrupted() {
    let mut in_flight = vec![work("b1")];
    assert_eq!(
        State::Flowing(Flow::Waiting).after(&Event::Interrupted, &mut in_flight),
        State::Flowing(Flow::Waiting)
    );
    assert_eq!(in_flight, vec![work("b1")]);
}
