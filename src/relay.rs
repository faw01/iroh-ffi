

use std::{str::FromStr, sync::Arc};

use crate::IrohError;

#[derive(Debug, Clone, uniffi::Record)]
pub struct RelayConfig {
    pub url: String,
    #[uniffi(default = None)]
    pub quic_port: Option<u16>,
    #[uniffi(default = None)]
    pub auth_token: Option<String>,
}

impl TryFrom<RelayConfig> for iroh::RelayConfig {
    type Error = IrohError;

    fn try_from(value: RelayConfig) -> Result<Self, Self::Error> {
        let url = iroh::RelayUrl::from_str(&value.url).map_err(anyhow::Error::from)?;
        let quic = value.quic_port.map(iroh_relay::RelayQuicConfig::new);
        let mut config = iroh::RelayConfig::new(url, quic);
        if let Some(token) = value.auth_token {
            config = config.with_auth_token(token);
        }
        Ok(config)
    }
}

impl From<&iroh::RelayConfig> for RelayConfig {
    fn from(value: &iroh::RelayConfig) -> Self {
        Self {
            url: value.url.to_string(),
            quic_port: value.quic.as_ref().map(|q| q.port),
            auth_token: value.auth_token.clone(),
        }
    }
}

#[derive(Debug, Clone, uniffi::Object)]
#[uniffi::export(Display)]
pub struct RelayMap(pub(crate) iroh::RelayMap);

impl From<iroh::RelayMap> for RelayMap {
    fn from(map: iroh::RelayMap) -> Self {
        Self(map)
    }
}

impl std::fmt::Display for RelayMap {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let urls: Vec<String> = self
            .0
            .urls::<Vec<_>>()
            .into_iter()
            .map(|u| u.to_string())
            .collect();
        write!(f, "RelayMap([{}])", urls.join(", "))
    }
}

#[uniffi::export]
impl RelayMap {

    #[uniffi::constructor]
    pub fn empty() -> Self {
        Self(iroh::RelayMap::empty())
    }



    #[uniffi::constructor]
    pub fn from_urls(urls: Vec<String>) -> Result<Self, IrohError> {
        let map = iroh::RelayMap::try_from_iter(urls.iter().map(|s| s.as_str()))
            .map_err(anyhow::Error::from)?;
        Ok(Self(map))
    }


    pub fn insert(&self, config: RelayConfig) -> Result<(), IrohError> {
        let config: iroh::RelayConfig = config.try_into()?;
        let url = config.url.clone();
        self.0.insert(url, Arc::new(config));
        Ok(())
    }



    pub fn remove(&self, url: String) -> Result<bool, IrohError> {
        let url = iroh::RelayUrl::from_str(&url).map_err(anyhow::Error::from)?;
        Ok(self.0.remove(&url).is_some())
    }


    pub fn contains(&self, url: String) -> Result<bool, IrohError> {
        let url = iroh::RelayUrl::from_str(&url).map_err(anyhow::Error::from)?;
        Ok(self.0.contains(&url))
    }


    pub fn get(&self, url: String) -> Result<Option<RelayConfig>, IrohError> {
        let url = iroh::RelayUrl::from_str(&url).map_err(anyhow::Error::from)?;
        Ok(self.0.get(&url).map(|c| (c.as_ref()).into()))
    }


    pub fn urls(&self) -> Vec<String> {
        self.0
            .urls::<Vec<_>>()
            .into_iter()
            .map(|u| u.to_string())
            .collect()
    }


    pub fn len(&self) -> u32 {
        self.0.len() as _
    }


    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

#[derive(Debug, Clone, uniffi::Object)]
#[uniffi::export(Display)]
pub struct RelayMode(pub(crate) iroh::RelayMode);

impl From<iroh::RelayMode> for RelayMode {
    fn from(mode: iroh::RelayMode) -> Self {
        Self(mode)
    }
}

impl std::fmt::Display for RelayMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.0 {
            iroh::RelayMode::Disabled => write!(f, "disabled"),
            iroh::RelayMode::Default => write!(f, "default"),
            iroh::RelayMode::Staging => write!(f, "staging"),
            iroh::RelayMode::Custom(map) => {
                write!(f, "custom({} relays)", map.len())
            }
        }
    }
}

#[uniffi::export]
impl RelayMode {

    #[uniffi::constructor]
    pub fn disabled() -> Self {
        Self(iroh::RelayMode::Disabled)
    }


    #[uniffi::constructor]
    pub fn default_mode() -> Self {
        Self(iroh::RelayMode::Default)
    }


    #[uniffi::constructor]
    pub fn staging() -> Self {
        Self(iroh::RelayMode::Staging)
    }


    #[uniffi::constructor]
    pub fn custom(map: &RelayMap) -> Self {
        Self(iroh::RelayMode::Custom(map.0.clone()))
    }


    #[uniffi::constructor]
    pub fn custom_from_urls(urls: Vec<String>) -> Result<Self, IrohError> {
        let urls: Vec<iroh::RelayUrl> = urls
            .into_iter()
            .map(|s| {
                iroh::RelayUrl::from_str(&s).map_err(|e| IrohError::from(anyhow::Error::from(e)))
            })
            .collect::<Result<Vec<_>, IrohError>>()?;
        Ok(Self(iroh::RelayMode::custom(urls)))
    }


    pub fn relay_map(&self) -> Arc<RelayMap> {
        Arc::new(self.0.relay_map().into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_relay_map_crud() {
        let map = RelayMap::empty();
        assert!(map.is_empty());

        let cfg = RelayConfig {
            url: "https://relay.example.org/".to_string(),
            quic_port: Some(7842),
            auth_token: Some("hunter2".to_string()),
        };
        map.insert(cfg.clone()).unwrap();
        assert_eq!(map.len(), 1);
        assert!(
            map.contains("https://relay.example.org/".to_string())
                .unwrap()
        );

        let got = map
            .get("https://relay.example.org/".to_string())
            .unwrap()
            .unwrap();
        assert_eq!(got.url, cfg.url);
        assert_eq!(got.quic_port, cfg.quic_port);
        assert_eq!(got.auth_token, cfg.auth_token);

        assert!(
            map.remove("https://relay.example.org/".to_string())
                .unwrap()
        );
        assert!(map.is_empty());
    }

    #[test]
    fn test_relay_mode_constructors() {
        let _ = RelayMode::disabled();
        let _ = RelayMode::default_mode();
        let _ = RelayMode::staging();
        let map = RelayMap::from_urls(vec!["https://r1.example.org/".to_string()]).unwrap();
        let _ = RelayMode::custom(&map);
        let _ = RelayMode::custom_from_urls(vec!["https://r2.example.org/".to_string()]).unwrap();
    }
}
