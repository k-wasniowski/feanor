use std::pin::Pin;

use crate::peer_connection::{ice_transport::{ice_candidate::RTCIceCandidate, ice_connection_state::RTCIceConnectionState, ice_gathering_state::RTCIceGatheringState}, signaling_state::RTCSignalingState};

pub mod rtc_peer_connection;
pub mod rtc_configuration;
pub mod policy;
mod peer_connection_impl;
mod ice_transport;
mod transport_controller;
mod peer_connection_observer;

pub mod signaling_state;
pub mod sdp;

pub type OnSignalingStateChangeHdlrFn = Box<
    dyn (FnMut(RTCSignalingState) -> Pin<Box<dyn Future<Output = ()> + Send + 'static>>)
        + Send
        + Sync,
>;

pub type OnICEConnectionStateChangeHdlrFn = Box<
    dyn (FnMut(RTCIceConnectionState) -> Pin<Box<dyn Future<Output = ()> + Send + 'static>>)
        + Send
        + Sync,
>;

pub type OnLocalCandidateHdlrFn = Box<
    dyn (FnMut(Option<RTCIceCandidate>) -> Pin<Box<dyn Future<Output = ()> + Send + 'static>>)
        + Send
        + Sync,
>;
    
pub type OnICEGatheringStateChangeHdlrFn = Box<
    dyn (FnMut(RTCIceGatheringState) -> Pin<Box<dyn Future<Output = ()> + Send + 'static>>)
        + Send
        + Sync,
>;

pub type OnGatheringCompleteHdlrFn =
    Box<dyn (FnMut() -> Pin<Box<dyn Future<Output = ()> + Send + 'static>>) + Send + Sync>;