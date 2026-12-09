//! Checks shared by routes and locations

use std::str::FromStr;

use http::{HeaderName, HeaderValue};

use crate::config::{RouteHeader, RouteUpstream};

/// Upstreams need an address, a port and a positive weight, and those whose certificate is
/// checked a name to check it for, over TLS (no upstreams is valid: requests get a `503`)
pub(super) fn validate_upstreams(upstreams: &[RouteUpstream]) -> Result<(), String> {
    for (index, upstream) in upstreams.iter().enumerate() {
        if upstream.ip.is_empty() {
            return Err(format!("upstreams[{index}].ip cannot be empty"));
        }
        if upstream.port == 0 {
            return Err(format!("upstreams[{index}].port must be greater than 0"));
        }
        if upstream.weight.is_some_and(|weight| weight <= 0) {
            return Err(format!("upstreams[{index}].weight must be greater than 0"));
        }
        // The certificate is checked for `sni`, over TLS
        let verified = upstream.verify == Some(true);
        if verified && upstream.sni.as_deref().is_none_or(str::is_empty) {
            return Err(format!(
                "upstreams[{index}].verify needs `sni`, the name checked"
            ));
        }
        if verified && !upstream.uses_tls() {
            return Err(format!(
                "upstreams[{index}].verify needs TLS (`tls = true`)"
            ));
        }
    }
    Ok(())
}

/// Headers to add must be valid header names and values
pub(super) fn validate_headers(headers: Option<&RouteHeader>) -> Result<(), String> {
    let headers_to_add = headers.and_then(|h| h.add.as_ref());
    for (index, header) in headers_to_add.into_iter().flatten().enumerate() {
        if HeaderName::from_str(&header.name).is_err()
            || HeaderValue::from_bytes(header.value.as_bytes()).is_err()
        {
            return Err(format!(
                "headers.add[{index}] is not a valid header: {:?}",
                header.name
            ));
        }
    }
    Ok(())
}
