use std::sync::Arc;

use tokio::sync::Mutex;

use crate::{Connection, EndpointId, IrohError};

#[derive(Debug, Clone, Copy, uniffi::Enum)]
pub enum Side {
    Client,

    Server,
}

impl From<iroh::endpoint::Side> for Side {
    fn from(s: iroh::endpoint::Side) -> Self {
        match s {
            iroh::endpoint::Side::Client => Side::Client,
            iroh::endpoint::Side::Server => Side::Server,
        }
    }
}

#[derive(Debug, Clone, uniffi::Enum)]
pub enum IncomingAddr {
    Ip {
        addr: String,
    },

    Relay {
        url: String,
        endpoint_id: Arc<EndpointId>,
    },

    Custom {
        description: String,
    },
}

impl From<iroh::endpoint::IncomingAddr> for IncomingAddr {
    fn from(addr: iroh::endpoint::IncomingAddr) -> Self {
        match addr {
            iroh::endpoint::IncomingAddr::Ip(socket) => IncomingAddr::Ip {
                addr: socket.to_string(),
            },
            iroh::endpoint::IncomingAddr::Relay { url, endpoint_id } => IncomingAddr::Relay {
                url: url.to_string(),
                endpoint_id: Arc::new(endpoint_id.into()),
            },
            iroh::endpoint::IncomingAddr::Custom(custom) => IncomingAddr::Custom {
                description: format!("{custom:?}"),
            },
            _ => IncomingAddr::Custom {
                description: "unknown".into(),
            },
        }
    }
}

#[derive(Debug, Clone, uniffi::Enum)]
pub enum IncomingLocalAddr {
    Ip { addr: Option<String> },

    Relay { url: String },

    Custom { description: Option<String> },
}

impl From<iroh::endpoint::LocalTransportAddr> for IncomingLocalAddr {
    fn from(value: iroh::endpoint::LocalTransportAddr) -> Self {
        match value {
            iroh::endpoint::LocalTransportAddr::Ip(ip) => IncomingLocalAddr::Ip {
                addr: ip.map(|i| i.to_string()),
            },
            iroh::endpoint::LocalTransportAddr::Relay(url) => IncomingLocalAddr::Relay {
                url: url.to_string(),
            },
            iroh::endpoint::LocalTransportAddr::Custom(custom) => IncomingLocalAddr::Custom {
                description: custom.map(|c| format!("{c:?}")),
            },
            _ => IncomingLocalAddr::Custom { description: None },
        }
    }
}

#[derive(uniffi::Object)]
pub struct Incoming(Mutex<Option<iroh::endpoint::Incoming>>);

impl Incoming {
    pub(crate) fn new(inner: iroh::endpoint::Incoming) -> Self {
        Self(Mutex::new(Some(inner)))
    }
}

#[uniffi::export]
impl Incoming {
    #[uniffi::method(async_runtime = "tokio")]
    pub async fn accept(&self) -> Result<Accepting, IrohError> {
        let inner = self
            .0
            .lock()
            .await
            .take()
            .ok_or_else(|| anyhow::anyhow!("Incoming has already been consumed"))?;
        let accepting = inner.accept()?;
        Ok(Accepting::new(accepting))
    }

    #[uniffi::method(async_runtime = "tokio")]
    pub async fn refuse(&self) -> Result<(), IrohError> {
        let inner = self
            .0
            .lock()
            .await
            .take()
            .ok_or_else(|| anyhow::anyhow!("Incoming has already been consumed"))?;
        inner.refuse();
        Ok(())
    }

    #[uniffi::method(async_runtime = "tokio")]
    pub async fn retry(&self) -> Result<(), IrohError> {
        let inner = self
            .0
            .lock()
            .await
            .take()
            .ok_or_else(|| anyhow::anyhow!("Incoming has already been consumed"))?;
        inner
            .retry()
            .map_err(|e| anyhow::anyhow!("retry failed: {e:?}").into())
    }

    #[uniffi::method(async_runtime = "tokio")]
    pub async fn ignore(&self) -> Result<(), IrohError> {
        let inner = self
            .0
            .lock()
            .await
            .take()
            .ok_or_else(|| anyhow::anyhow!("Incoming has already been consumed"))?;
        inner.ignore();
        Ok(())
    }

    #[uniffi::method(async_runtime = "tokio")]
    pub async fn local_addr(&self) -> Result<IncomingLocalAddr, IrohError> {
        let guard = self.0.lock().await;
        let inner = guard
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("Incoming has already been consumed"))?;
        Ok(inner.local_addr().into())
    }

    #[uniffi::method(async_runtime = "tokio")]
    pub async fn remote_addr(&self) -> Result<IncomingAddr, IrohError> {
        let guard = self.0.lock().await;
        let inner = guard
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("Incoming has already been consumed"))?;
        Ok(inner.remote_addr().into())
    }

    #[uniffi::method(async_runtime = "tokio")]
    pub async fn remote_addr_validated(&self) -> Result<bool, IrohError> {
        let guard = self.0.lock().await;
        let inner = guard
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("Incoming has already been consumed"))?;
        Ok(inner.remote_addr_validated())
    }
}

#[derive(uniffi::Object)]
pub struct Accepting(Mutex<Option<iroh::endpoint::Accepting>>);

impl Accepting {
    pub(crate) fn new(inner: iroh::endpoint::Accepting) -> Self {
        Self(Mutex::new(Some(inner)))
    }
}

#[uniffi::export]
impl Accepting {
    #[uniffi::method(async_runtime = "tokio")]
    pub async fn connect(&self) -> Result<Connection, IrohError> {
        let inner = self
            .0
            .lock()
            .await
            .take()
            .ok_or_else(|| anyhow::anyhow!("Accepting has already been consumed"))?;
        let conn = inner.await.map_err(|e| anyhow::anyhow!("{e:?}"))?;
        Ok(conn.into())
    }

    #[uniffi::method(async_runtime = "tokio")]
    pub async fn alpn(&self) -> Result<Vec<u8>, IrohError> {
        let mut guard = self.0.lock().await;
        let inner = guard
            .as_mut()
            .ok_or_else(|| anyhow::anyhow!("Accepting has already been consumed"))?;
        Ok(inner.alpn().await?)
    }
}

#[derive(uniffi::Object)]
pub struct Connecting(Mutex<Option<iroh::endpoint::Connecting>>);

impl Connecting {
    pub(crate) fn new(inner: iroh::endpoint::Connecting) -> Self {
        Self(Mutex::new(Some(inner)))
    }
}

#[uniffi::export]
impl Connecting {
    #[uniffi::method(async_runtime = "tokio")]
    pub async fn connect(&self) -> Result<Connection, IrohError> {
        let inner = self
            .0
            .lock()
            .await
            .take()
            .ok_or_else(|| anyhow::anyhow!("Connecting has already been consumed"))?;
        let conn = inner.await.map_err(|e| anyhow::anyhow!("{e:?}"))?;
        Ok(conn.into())
    }

    #[uniffi::method(async_runtime = "tokio")]
    pub async fn alpn(&self) -> Result<Vec<u8>, IrohError> {
        let mut guard = self.0.lock().await;
        let inner = guard
            .as_mut()
            .ok_or_else(|| anyhow::anyhow!("Connecting has already been consumed"))?;
        Ok(inner.alpn().await?)
    }

    #[uniffi::method(async_runtime = "tokio")]
    pub async fn remote_id(&self) -> Result<Arc<EndpointId>, IrohError> {
        let guard = self.0.lock().await;
        let inner = guard
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("Connecting has already been consumed"))?;
        Ok(Arc::new(inner.remote_id().into()))
    }
}
