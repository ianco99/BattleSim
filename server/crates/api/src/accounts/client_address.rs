use std::net::{IpAddr, SocketAddr};

use axum::extract::{ConnectInfo, FromRequestParts};
use axum::http::HeaderValue;
use axum::http::request::Parts;

use crate::{ApiError, ApplicationState};

pub struct ClientAddress(pub IpAddr);

impl ClientAddress {
    fn from_proxy(header_value: &HeaderValue) -> Option<IpAddr> {
        header_value.to_str().ok()?.trim().parse::<IpAddr>().ok()
    }
}

impl FromRequestParts<ApplicationState> for ClientAddress {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &ApplicationState,
    ) -> Result<ClientAddress, ApiError> {
        if let Some(header_name) = &state.configuration.client_address_header
            && let Some(header_value) = parts.headers.get(header_name)
            && let Some(address) = ClientAddress::from_proxy(header_value)
        {
            return Ok(ClientAddress(address));
        }

        let connection: ConnectInfo<SocketAddr> =
            ConnectInfo::<SocketAddr>::from_request_parts(parts, state)
                .await
                .map_err(ApiError::internal)?;
        Ok(ClientAddress(connection.0.ip()))
    }
}
