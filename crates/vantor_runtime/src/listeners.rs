//! Resolve listener addresses before initializing any storage.
use anyhow::{Context, Result};
use std::env::{self, VarError};
use std::net::{Ipv4Addr, SocketAddr};

fn port(name: &str, default: u16) -> Result<u16> {
    match env::var(name) {
        Ok(value) => value
            .parse()
            .with_context(|| format!("Invalid port in {name}: {value}")),
        Err(VarError::NotPresent) => Ok(default),
        Err(error) => Err(error).with_context(|| format!("Cannot read {name}")),
    }
}

pub fn http_port() -> Result<u16> {
    port("VANTOR_SERVER_PORT", 8000)
}

pub fn address(port: u16) -> SocketAddr {
    (Ipv4Addr::UNSPECIFIED, port).into()
}

pub fn grpc_address() -> Result<SocketAddr> {
    port("VANTOR_GRPC_PORT", 50051).map(address)
}

pub fn metrics_address(http_port: u16) -> Result<SocketAddr> {
    http_port
        .checked_add(1)
        .map(address)
        .context("VANTOR_SERVER_PORT must be below 65535 to leave a port for metrics")
}

#[derive(Debug, PartialEq, Eq)]
pub struct Listeners {
    pub http: Option<SocketAddr>,
    pub grpc: Option<SocketAddr>,
    pub metrics: Option<SocketAddr>,
}

impl Listeners {
    pub fn from_env(http: bool, grpc: bool, metrics: bool) -> Result<Self> {
        let base = (http || metrics).then(http_port).transpose()?;
        Self::new(
            base.filter(|_| http).map(address),
            grpc.then(grpc_address).transpose()?,
            base.filter(|_| metrics).map(metrics_address).transpose()?,
        )
    }

    fn new(
        http: Option<SocketAddr>,
        grpc: Option<SocketAddr>,
        metrics: Option<SocketAddr>,
    ) -> Result<Self> {
        if let Some(grpc) = grpc.filter(|addr| addr.port() != 0) {
            anyhow::ensure!(Some(grpc) != http, "HTTP and gRPC both use {grpc}");
            anyhow::ensure!(Some(grpc) != metrics, "Metrics and gRPC both use {grpc}");
        }
        Ok(Self {
            http,
            grpc,
            metrics,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conflicting_ports_are_rejected_before_startup() {
        let http = Some(address(8000));
        let metrics = Some(address(8001));
        assert!(Listeners::new(http, http, metrics).is_err());
        assert!(Listeners::new(None, metrics, metrics).is_err());
        assert!(Listeners::new(http, Some(address(50051)), metrics).is_ok());
    }

    #[test]
    fn ephemeral_listeners_can_share_port_zero() {
        let dynamic = Some(address(0));
        assert!(Listeners::new(dynamic, dynamic, None).is_ok());
    }

    #[test]
    fn metrics_port_cannot_overflow() {
        assert_eq!(metrics_address(8000).unwrap().port(), 8001);
        assert_eq!(metrics_address(65534).unwrap().port(), 65535);
        assert!(metrics_address(65535).is_err());
    }
}
