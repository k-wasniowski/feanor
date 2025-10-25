use crate::peer_connection::policy::rtc_bundle_policy::RTCBundlePolicy;

#[derive(Default, Clone)]
pub struct RTCConfiguration {
    pub bundle_policy: RTCBundlePolicy,
}
