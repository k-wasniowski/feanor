use std::sync::Mutex;
use crate::peer_connection::{ice_transport::{ice_candidate::RTCIceCandidate, ice_connection_state::RTCIceConnectionState, ice_gathering_state::RTCIceGatheringState}, OnICEConnectionStateChangeHdlrFn, OnICEGatheringStateChangeHdlrFn, OnLocalCandidateHdlrFn};

pub trait PeerConnectionObserver: Send + Sync + 'static {
    fn on_ice_candidate(&self, candidate: Option<RTCIceCandidate>);
    fn on_ice_connection_state_change(&self, state: RTCIceConnectionState);
    fn on_ice_gathering_state_change(&self, state: RTCIceGatheringState);
}

pub struct BasicPeerConnectionObserver {
    pub on_ice_candidate_hdlr: Mutex<Option<OnLocalCandidateHdlrFn>>,
    pub on_ice_connection_state_change_hdlr: Mutex<Option<OnICEConnectionStateChangeHdlrFn>>,
    pub on_ice_gathering_state_change_hdlr: Mutex<Option<OnICEGatheringStateChangeHdlrFn>>,
}

impl BasicPeerConnectionObserver {
    pub fn new() -> Self {
        Self {
            on_ice_candidate_hdlr: Mutex::new(None),
            on_ice_connection_state_change_hdlr: Mutex::new(None),
            on_ice_gathering_state_change_hdlr: Mutex::new(None),
        }
    }

    pub fn set_ice_candidate_handler(&self, f: OnLocalCandidateHdlrFn) {
        if let Ok(mut handler_opt) = self.on_ice_candidate_hdlr.lock() {
            *handler_opt = Some(f);
        }
    }

    pub fn set_ice_connection_state_change_handler(&self, f: OnICEConnectionStateChangeHdlrFn) {
        if let Ok(mut handler_opt) = self.on_ice_connection_state_change_hdlr.lock() {
            *handler_opt = Some(f);
        }
    }

    pub fn set_ice_gathering_state_change_handler(&self, f: OnICEGatheringStateChangeHdlrFn) {
        if let Ok(mut handler_opt) = self.on_ice_gathering_state_change_hdlr.lock() {
            *handler_opt = Some(f);
        }
    }
}

impl PeerConnectionObserver for BasicPeerConnectionObserver {
    fn on_ice_candidate(&self, candidate: Option<RTCIceCandidate>) {
        if let Ok(mut handler_opt) = self.on_ice_candidate_hdlr.lock() {
            if let Some(handler) = &mut *handler_opt {
                let _ = handler(candidate);
            }
        }
    }

    fn on_ice_connection_state_change(&self, state: RTCIceConnectionState) {
        if let Ok(mut handler_opt) = self.on_ice_connection_state_change_hdlr.lock() {
            if let Some(handler) = &mut *handler_opt {
                let _ = handler(state);
            }
        }
    }

    fn on_ice_gathering_state_change(&self, state: RTCIceGatheringState) {
        if let Ok(mut handler_opt) = self.on_ice_gathering_state_change_hdlr.lock() {
            if let Some(handler) = &mut *handler_opt {
                let _ = handler(state);
            }
        }
    }
}