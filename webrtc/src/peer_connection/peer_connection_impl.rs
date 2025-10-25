use std::sync::Arc;

use crate::peer_connection::{ice_transport::ice_transport_factory::{BasicIceTransportFactory, IceTransportFactory}, peer_connection_observer::PeerConnectionObserver, transport_controller::TransportController, OnLocalCandidateHdlrFn};

pub struct PeerConnectionImpl {
    observer: Arc<dyn PeerConnectionObserver>,
    ice_transport_factory: Arc<dyn IceTransportFactory>,
    transport_controller: TransportController,
}

impl PeerConnectionImpl {
    pub fn new(observer: Arc<dyn PeerConnectionObserver>) -> Self {
        PeerConnectionImpl {
            observer,
            ice_transport_factory: Arc::new(BasicIceTransportFactory::new()),
            transport_controller: TransportController::new(),
        }
    }

    pub fn set_local_description(&self) {
        // Implementation would go 
        
        //  Trigger ICE candidate gathering
        self.transport_controller.start_gathering();
    }

    pub fn set_remote_description(&self) {
        // Implementation would go here
    }
}