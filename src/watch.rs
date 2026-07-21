

use std::sync::Arc;

use iroh::Watcher;
use n0_future::{StreamExt, task::AbortOnDropHandle};
use tokio::sync::Mutex;

use crate::{CallbackError, EndpointAddr};

#[uniffi::export(with_foreign)]
#[async_trait::async_trait]
pub trait AddrChangeCallback: Send + Sync + 'static {
    async fn on_change(&self, addr: Arc<EndpointAddr>) -> Result<(), CallbackError>;
}

#[uniffi::export(with_foreign)]
#[async_trait::async_trait]
pub trait HomeRelayCallback: Send + Sync + 'static {
    async fn on_change(&self, relay_urls: Vec<String>) -> Result<(), CallbackError>;
}

#[uniffi::export(with_foreign)]
#[async_trait::async_trait]
pub trait NetworkChangeCallback: Send + Sync + 'static {
    async fn on_change(&self) -> Result<(), CallbackError>;
}

#[derive(uniffi::Object)]
pub struct WatchHandle {
    task: Mutex<Option<AbortOnDropHandle<()>>>,
}

impl WatchHandle {
    pub(crate) fn new(task: AbortOnDropHandle<()>) -> Self {
        Self {
            task: Mutex::new(Some(task)),
        }
    }
}

#[uniffi::export]
impl WatchHandle {

    #[uniffi::method(async_runtime = "tokio")]
    pub async fn stop(&self) {
        self.task.lock().await.take();
    }
}

pub(crate) fn spawn_watch_addr(
    endpoint: iroh::Endpoint,
    cb: Arc<dyn AddrChangeCallback>,
) -> WatchHandle {
    let task = n0_future::task::spawn(async move {
        let mut stream = endpoint.watch_addr().stream();
        while let Some(addr) = stream.next().await {
            let mapped: EndpointAddr = addr.into();
            if let Err(err) = cb.on_change(Arc::new(mapped)).await {
                tracing::warn!("addr change callback error: {err:?}");
                break;
            }
        }
    });
    WatchHandle::new(AbortOnDropHandle::new(task))
}

pub(crate) fn spawn_home_relay_watch(
    endpoint: iroh::Endpoint,
    cb: Arc<dyn HomeRelayCallback>,
) -> WatchHandle {
    let task = n0_future::task::spawn(async move {
        let mut stream = endpoint.home_relay_status().stream();
        while let Some(statuses) = stream.next().await {
            let urls: Vec<String> = statuses.into_iter().map(|s| s.url().to_string()).collect();
            if let Err(err) = cb.on_change(urls).await {
                tracing::warn!("home relay callback error: {err:?}");
                break;
            }
        }
    });
    WatchHandle::new(AbortOnDropHandle::new(task))
}

pub(crate) fn spawn_network_change_watch(
    endpoint: iroh::Endpoint,
    cb: Arc<dyn NetworkChangeCallback>,
) -> WatchHandle {
    let task = n0_future::task::spawn(async move {
        loop {
            endpoint.network_change().await;
            if let Err(err) = cb.on_change().await {
                tracing::warn!("network change callback error: {err:?}");
                break;
            }
        }
    });
    WatchHandle::new(AbortOnDropHandle::new(task))
}
