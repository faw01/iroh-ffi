

use std::time::Duration;

use iroh_services::{Client, ClientBuilder};

use crate::{Endpoint, IrohError};

#[derive(derive_more::Debug, Default, uniffi::Record)]
pub struct ServicesOptions {


    #[uniffi(default = None)]
    pub api_secret: Option<String>,

    #[uniffi(default = None)]
    pub api_secret_from_env: Option<bool>,


    #[uniffi(default = None)]
    pub ssh_key_pem: Option<String>,

    #[uniffi(default = None)]
    pub name: Option<String>,


    #[uniffi(default = None)]
    pub metrics_interval_ms: Option<u64>,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct DiagnosticsSummary {

    pub endpoint_id: String,

    pub direct_addrs: Vec<String>,

    pub iroh_version: String,

    pub iroh_services_version: String,

    pub has_net_report: bool,

    pub upnp: Option<bool>,

    pub pcp: Option<bool>,

    pub nat_pmp: Option<bool>,
}

impl From<iroh_services::net_diagnostics::DiagnosticsReport> for DiagnosticsSummary {
    fn from(r: iroh_services::net_diagnostics::DiagnosticsReport) -> Self {
        let (upnp, pcp, nat_pmp) = match r.portmap_probe {
            Some(p) => (Some(p.upnp), Some(p.pcp), Some(p.nat_pmp)),
            None => (None, None, None),
        };
        Self {
            endpoint_id: r.endpoint_id.to_string(),
            direct_addrs: r.direct_addrs.into_iter().map(|s| s.to_string()).collect(),
            iroh_version: r.iroh_version,
            iroh_services_version: r.iroh_services_version,
            has_net_report: r.net_report.is_some(),
            upnp,
            pcp,
            nat_pmp,
        }
    }
}

#[derive(Clone, uniffi::Object)]
pub struct ServicesClient {
    inner: Client,
}

#[uniffi::export]
impl ServicesClient {

    #[uniffi::constructor(async_runtime = "tokio")]
    pub async fn create(endpoint: &Endpoint, options: ServicesOptions) -> Result<Self, IrohError> {
        let mut builder: ClientBuilder = Client::builder(endpoint.raw());

        let creds_set = [
            options.api_secret.is_some(),
            options.api_secret_from_env.unwrap_or(false),
            options.ssh_key_pem.is_some(),
        ]
        .into_iter()
        .filter(|x| *x)
        .count();
        if creds_set == 0 {
            return Err(anyhow::anyhow!(
                "ServicesOptions requires one of api_secret, api_secret_from_env=true, or ssh_key_pem"
            )
            .into());
        }
        if creds_set > 1 {
            return Err(anyhow::anyhow!(
                "ServicesOptions: supply only one of api_secret / api_secret_from_env / ssh_key_pem"
            )
            .into());
        }

        if let Some(secret) = options.api_secret {
            builder = builder
                .api_secret_from_str(&secret)
                .map_err(|e| anyhow::anyhow!("invalid api secret: {e:?}"))?;
        } else if options.api_secret_from_env.unwrap_or(false) {
            builder = builder
                .api_secret_from_env()
                .map_err(|e| anyhow::anyhow!("api secret env var: {e:?}"))?;
        } else if let Some(pem) = options.ssh_key_pem {
            builder = builder
                .ssh_key(&pem)
                .map_err(|e| anyhow::anyhow!("invalid ssh key: {e:?}"))?;
        }

        if let Some(name) = options.name {
            builder = builder
                .name(name)
                .map_err(|e| anyhow::anyhow!("invalid name: {e:?}"))?;
        }
        if let Some(ms) = options.metrics_interval_ms {
            if ms == 0 {
                builder = builder.disable_metrics_interval();
            } else {
                builder = builder.metrics_interval(Duration::from_millis(ms));
            }
        }

        let inner = builder
            .build()
            .await
            .map_err(|e| anyhow::anyhow!("services build failed: {e:?}"))?;
        Ok(ServicesClient { inner })
    }


    #[uniffi::method(async_runtime = "tokio")]
    pub async fn name(&self) -> Result<Option<String>, IrohError> {
        self.inner
            .name()
            .await
            .map_err(|e| anyhow::anyhow!("{e:?}").into())
    }


    #[uniffi::method(async_runtime = "tokio")]
    pub async fn set_name(&self, name: String) -> Result<(), IrohError> {
        self.inner
            .set_name(name)
            .await
            .map_err(|e| anyhow::anyhow!("{e:?}").into())
    }


    #[uniffi::method(async_runtime = "tokio")]
    pub async fn ping(&self) -> Result<(), IrohError> {
        self.inner
            .ping()
            .await
            .map(|_| ())
            .map_err(|e| anyhow::anyhow!("{e:?}").into())
    }



    #[uniffi::method(async_runtime = "tokio")]
    pub async fn push_metrics(&self) -> Result<(), IrohError> {
        self.inner
            .push_metrics()
            .await
            .map_err(|e| anyhow::anyhow!("{e:?}").into())
    }



    #[uniffi::method(async_runtime = "tokio")]
    pub async fn submit_network_diagnostics(
        &self,
        send: bool,
    ) -> Result<DiagnosticsSummary, IrohError> {
        let report = self
            .inner
            .net_diagnostics(send)
            .await
            .map_err(|e| anyhow::anyhow!("{e:?}"))?;
        Ok(report.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Endpoint, EndpointOptions};





    const FAKE_API_SECRET: &str = "servicesaaqaobyha4dqobyha4dqobyha4dqobyha4dqobyha4dqobyha4dqob75c4sdqwvay5nwj63yzvqc7iozsh66x53lcpcy5vyc5ledl2pwdaaa";

    async fn minimal_endpoint() -> Endpoint {
        Endpoint::bind(EndpointOptions {
            preset: Some(crate::preset_minimal()),
            ..Default::default()
        })
        .await
        .unwrap()
    }

    #[tokio::test]
    async fn test_services_client_boots_with_fake_secret() {
        let ep = minimal_endpoint().await;
        let client = ServicesClient::create(
            &ep,
            ServicesOptions {
                api_secret: Some(FAKE_API_SECRET.to_string()),
                ..Default::default()
            },
        )
        .await
        .expect("client should construct (lazy connection)");

        drop(client);
        ep.close().await.unwrap();
    }

    #[tokio::test]
    async fn test_services_client_rejects_no_credentials() {
        let ep = minimal_endpoint().await;
        let res = ServicesClient::create(&ep, ServicesOptions::default()).await;
        assert!(res.is_err(), "must reject when no credential is supplied");
        ep.close().await.unwrap();
    }

    #[tokio::test]
    async fn test_services_client_rejects_two_credentials() {
        let ep = minimal_endpoint().await;
        let res = ServicesClient::create(
            &ep,
            ServicesOptions {
                api_secret: Some(FAKE_API_SECRET.to_string()),
                api_secret_from_env: Some(true),
                ..Default::default()
            },
        )
        .await;
        assert!(res.is_err(), "must reject when >1 credentials supplied");
        ep.close().await.unwrap();
    }

    #[tokio::test]
    async fn test_services_client_rejects_malformed_secret() {
        let ep = minimal_endpoint().await;
        let res = ServicesClient::create(
            &ep,
            ServicesOptions {
                api_secret: Some("not-a-valid-ticket".to_string()),
                ..Default::default()
            },
        )
        .await;
        assert!(res.is_err(), "must reject a malformed api secret");
        ep.close().await.unwrap();
    }
}
