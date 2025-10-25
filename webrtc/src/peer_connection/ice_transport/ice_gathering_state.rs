use std::fmt;

/// ICEGatheringState represents the current state of the ICE gathering process.
#[derive(Default, Debug, Copy, Clone, PartialEq, Eq)]
pub enum RTCIceGatheringState {
    #[default]
    Unspecified,

    /// ICEGatheringStateNew indicates object has been created but
    /// gather() has not been called.
    New,

    /// ICEGatheringStateGathering indicates gather() has been called,
    /// and the ICEGathering is in the process of gathering candidates.
    Gathering,

    /// ICEGatheringStateComplete indicates the ICEGathering has completed gathering.
    Complete,

    /// ICEGatheringStateClosed indicates the closed state can only be entered
    /// when the ICEGathering has been closed intentionally by calling close().
    Closed,
}
