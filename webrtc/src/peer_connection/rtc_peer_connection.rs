use std::sync::Arc;

use crate::peer_connection::peer_connection_observer::{BasicPeerConnectionObserver, PeerConnectionObserver};
use crate::peer_connection::rtc_configuration::RTCConfiguration;

use crate::peer_connection::peer_connection_impl::PeerConnectionImpl;
use crate::peer_connection::{OnICEConnectionStateChangeHdlrFn, OnICEGatheringStateChangeHdlrFn, OnLocalCandidateHdlrFn};

pub struct RTCPeerConnection {
    config: RTCConfiguration,

    observer: Arc<BasicPeerConnectionObserver>,

    internal: PeerConnectionImpl,
}

impl RTCPeerConnection {
    pub fn new(config: RTCConfiguration) -> Self {
        let observer = Arc::new(BasicPeerConnectionObserver::new());
        
        let internal = PeerConnectionImpl::new(observer.clone());

        Self { config, observer, internal }
    }

    pub fn on_ice_candidate(&self, f: OnLocalCandidateHdlrFn) {
        self.observer.set_ice_candidate_handler(f);
    }

    pub fn on_ice_connection_state_change(&self, f: OnICEConnectionStateChangeHdlrFn) {
        self.observer.set_ice_connection_state_change_handler(f);
    }

    pub fn on_ice_gathering_state_change(&self, f: OnICEGatheringStateChangeHdlrFn) {
        self.observer.set_ice_gathering_state_change_handler(f);
    }
}