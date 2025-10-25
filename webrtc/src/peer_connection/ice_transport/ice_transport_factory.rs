use crate::peer_connection::ice_transport::ice_transport::RTCIceTransport;

pub trait IceTransportFactory: Send + Sync + 'static {
    fn create_ice_transport(&self, name: String, component: i32) -> RTCIceTransport;
}

pub struct BasicIceTransportFactory;

impl BasicIceTransportFactory {
    pub fn new() -> Self {
        BasicIceTransportFactory {}
    }
}

impl IceTransportFactory for BasicIceTransportFactory {
    fn create_ice_transport(&self, name: String, component: i32) -> RTCIceTransport {
        RTCIceTransport::new()
    }
}