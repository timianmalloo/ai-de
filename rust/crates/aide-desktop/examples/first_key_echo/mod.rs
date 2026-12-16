//! Effect-free first-key routing decisions shared by the Win32 smoke path.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum SmokeMode {
    Echo,
    Refuse,
}

impl SmokeMode {
    pub(crate) fn parse(value: &str) -> Option<Self> {
        match value {
            "echo" => Some(Self::Echo),
            "refuse" => Some(Self::Refuse),
            _ => None,
        }
    }

    pub(crate) const fn receipt_name(self) -> &'static str {
        match self {
            Self::Echo => "echo",
            Self::Refuse => "refuse",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum SpawnPlan {
    SelectedAndDecoy,
    ConfirmedFailureAndDecoy,
}

impl SmokeMode {
    pub(crate) const fn spawn_plan(self) -> SpawnPlan {
        match self {
            Self::Echo => SpawnPlan::SelectedAndDecoy,
            Self::Refuse => SpawnPlan::ConfirmedFailureAndDecoy,
        }
    }
}

#[derive(Debug, Default)]
pub(crate) struct FirstKey {
    taken: bool,
}

impl FirstKey {
    pub(crate) fn take(&mut self, byte: u8) -> Option<u8> {
        if self.taken || !(32..=126).contains(&byte) {
            return None;
        }
        self.taken = true;
        Some(byte)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Transcript {
    pub(crate) selected_bytes: usize,
    pub(crate) echo_byte: Option<u8>,
    pub(crate) selected_result_ok: bool,
    pub(crate) selected_launch_failed: bool,
    pub(crate) decoy_bytes: usize,
    pub(crate) draft_unchanged: bool,
    pub(crate) cleanup_complete: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Outcome {
    Echoed,
    Refused,
}

pub(crate) fn terminal(mode: SmokeMode, first: u8, transcript: Transcript) -> Option<Outcome> {
    if !(32..=126).contains(&first) || !transcript.draft_unchanged || !transcript.cleanup_complete {
        return None;
    }
    match mode {
        SmokeMode::Echo
            if !transcript.selected_launch_failed
                && transcript.selected_result_ok
                && transcript.selected_bytes == 1
                && transcript.echo_byte == Some(first)
                && transcript.decoy_bytes == 0 =>
        {
            Some(Outcome::Echoed)
        }
        SmokeMode::Refuse
            if transcript.selected_launch_failed
                && transcript.selected_result_ok
                && transcript.selected_bytes == 0
                && transcript.echo_byte.is_none()
                && transcript.decoy_bytes == 0 =>
        {
            Some(Outcome::Refused)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_printable_byte_is_taken_exactly_once() {
        let mut first = FirstKey::default();
        assert_eq!(first.take(b'A'), Some(b'A'));
        assert_eq!(first.take(b'B'), None);
    }

    #[test]
    fn echo_requires_owned_selected_byte_and_silent_distinct_decoy() {
        let transcript = Transcript {
            selected_bytes: 1,
            echo_byte: Some(b'Z'),
            selected_result_ok: true,
            selected_launch_failed: false,
            decoy_bytes: 0,
            draft_unchanged: true,
            cleanup_complete: true,
        };
        assert_eq!(
            terminal(SmokeMode::Echo, b'Z', transcript),
            Some(Outcome::Echoed)
        );
        assert_eq!(
            terminal(
                SmokeMode::Echo,
                b'Z',
                Transcript {
                    decoy_bytes: 1,
                    ..transcript
                }
            ),
            None
        );
    }

    #[test]
    fn refusal_denies_selected_start_without_an_alternate_recipient() {
        assert_eq!(
            SmokeMode::Refuse.spawn_plan(),
            SpawnPlan::ConfirmedFailureAndDecoy
        );
        let refused = Transcript {
            selected_bytes: 0,
            echo_byte: None,
            selected_result_ok: true,
            selected_launch_failed: true,
            decoy_bytes: 0,
            draft_unchanged: true,
            cleanup_complete: true,
        };
        assert_eq!(
            terminal(SmokeMode::Refuse, b'R', refused),
            Some(Outcome::Refused)
        );
        assert_eq!(
            terminal(
                SmokeMode::Refuse,
                b'R',
                Transcript {
                    selected_bytes: 1,
                    ..refused
                }
            ),
            None
        );
    }

    #[test]
    fn terminal_proof_fails_closed_without_draft_invariance_or_cleanup() {
        let transcript = Transcript {
            selected_bytes: 1,
            echo_byte: Some(b'Q'),
            selected_result_ok: true,
            selected_launch_failed: false,
            decoy_bytes: 0,
            draft_unchanged: false,
            cleanup_complete: true,
        };
        assert_eq!(terminal(SmokeMode::Echo, b'Q', transcript), None);
        assert_eq!(
            terminal(
                SmokeMode::Echo,
                b'Q',
                Transcript {
                    draft_unchanged: true,
                    cleanup_complete: false,
                    ..transcript
                }
            ),
            None
        );
    }

    #[test]
    fn echo_declines_empty_malformed_wrong_or_unsuccessful_output() {
        let accepted = Transcript {
            selected_bytes: 1,
            echo_byte: Some(b'X'),
            selected_result_ok: true,
            selected_launch_failed: false,
            decoy_bytes: 0,
            draft_unchanged: true,
            cleanup_complete: true,
        };
        for rejected in [
            Transcript {
                selected_bytes: 0,
                echo_byte: None,
                ..accepted
            },
            Transcript {
                selected_bytes: 2,
                echo_byte: None,
                ..accepted
            },
            Transcript {
                echo_byte: Some(b'Y'),
                ..accepted
            },
            Transcript {
                selected_result_ok: false,
                ..accepted
            },
        ] {
            assert_eq!(terminal(SmokeMode::Echo, b'X', rejected), None);
        }
    }

    #[test]
    fn refusal_requires_confirmed_selected_launch_failure() {
        let refused = Transcript {
            selected_bytes: 0,
            echo_byte: None,
            selected_result_ok: true,
            selected_launch_failed: false,
            decoy_bytes: 0,
            draft_unchanged: true,
            cleanup_complete: true,
        };
        assert_eq!(terminal(SmokeMode::Refuse, b'R', refused), None);
    }
}
