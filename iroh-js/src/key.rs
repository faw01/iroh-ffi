use std::str::FromStr;

use napi::bindgen_prelude::*;
use napi_derive::napi;

#[derive(Debug, Clone, Eq)]
#[napi]
pub struct EndpointId {
    key: [u8; 32],
}

impl From<iroh::EndpointId> for EndpointId {
    fn from(key: iroh::EndpointId) -> Self {
        EndpointId {
            key: *key.as_bytes(),
        }
    }
}

impl From<&EndpointId> for iroh::EndpointId {
    fn from(key: &EndpointId) -> Self {
        iroh::EndpointId::from_bytes(&key.key).expect("EndpointId bytes are always valid")
    }
}

impl EndpointId {
    pub(crate) fn raw_bytes(&self) -> [u8; 32] {
        self.key
    }

    pub(crate) fn from_raw_bytes(key: [u8; 32]) -> Self {
        EndpointId { key }
    }
}

#[napi]
impl EndpointId {

    #[napi]
    pub fn equals(&self, other: &EndpointId) -> bool {
        *self == *other
    }


    #[napi]
    pub fn to_bytes(&self) -> Vec<u8> {
        self.key.to_vec()
    }


    #[napi(factory)]
    pub fn from_string(s: String) -> Result<Self> {
        let key = iroh::EndpointId::from_str(&s).map_err(anyhow::Error::from)?;
        Ok(key.into())
    }


    #[napi(factory)]
    pub fn from_bytes(bytes: Vec<u8>) -> Result<Self> {
        let bytes: [u8; 32] = bytes
            .try_into()
            .map_err(|_| anyhow::anyhow!("EndpointId requires exactly 32 bytes"))?;
        let key = iroh::EndpointId::from_bytes(&bytes).map_err(anyhow::Error::from)?;
        Ok(key.into())
    }


    #[napi]
    pub fn fmt_short(&self) -> String {
        iroh::EndpointId::from(self).fmt_short().to_string()
    }


    #[napi]
    pub fn to_string(&self) -> String {
        iroh::EndpointId::from(self).to_string()
    }


    #[napi]
    pub fn verify(&self, message: Vec<u8>, signature: &Signature) -> Result<()> {
        iroh::EndpointId::from(self)
            .verify(&message, &signature.0)
            .map_err(|e| anyhow::anyhow!("signature verification failed: {e:?}").into())
    }
}

impl PartialEq for EndpointId {
    fn eq(&self, other: &EndpointId) -> bool {
        self.key == other.key
    }
}

#[derive(Debug, Clone)]
#[napi]
pub struct SecretKey(pub(crate) iroh::SecretKey);

impl From<iroh::SecretKey> for SecretKey {
    fn from(key: iroh::SecretKey) -> Self {
        SecretKey(key)
    }
}

#[napi]
impl SecretKey {

    #[napi(factory)]
    pub fn generate() -> Self {
        SecretKey(iroh::SecretKey::generate())
    }


    #[napi(factory)]
    pub fn from_bytes(bytes: Vec<u8>) -> Result<Self> {
        let bytes: [u8; 32] = bytes
            .try_into()
            .map_err(|_| anyhow::anyhow!("SecretKey requires exactly 32 bytes"))?;
        Ok(SecretKey(iroh::SecretKey::from_bytes(&bytes)))
    }


    #[napi]
    pub fn to_bytes(&self) -> Vec<u8> {
        self.0.to_bytes().to_vec()
    }


    #[napi]
    pub fn public(&self) -> EndpointId {
        self.0.public().into()
    }


    #[napi]
    pub fn sign(&self, message: Vec<u8>) -> Signature {
        Signature(self.0.sign(&message))
    }
}

#[derive(Debug, Clone)]
#[napi]
pub struct Signature(pub(crate) iroh_base::Signature);

#[napi]
impl Signature {

    #[napi(factory)]
    pub fn from_bytes(bytes: Vec<u8>) -> Result<Self> {
        let bytes: [u8; 64] = bytes
            .try_into()
            .map_err(|_| anyhow::anyhow!("Signature requires exactly 64 bytes"))?;
        Ok(Signature(iroh_base::Signature::from_bytes(&bytes)))
    }


    #[napi]
    pub fn to_bytes(&self) -> Vec<u8> {
        self.0.to_bytes().to_vec()
    }


    #[napi]
    pub fn to_string(&self) -> String {
        self.0
            .to_bytes()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    }
}
