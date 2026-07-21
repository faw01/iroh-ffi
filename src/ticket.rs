use std::sync::Arc;

use iroh_tickets::Ticket as _;

use crate::{EndpointAddr, IrohError};

#[derive(Debug, uniffi::Object)]
#[uniffi::export(Display)]
pub struct EndpointTicket(iroh_tickets::endpoint::EndpointTicket);

impl From<iroh_tickets::endpoint::EndpointTicket> for EndpointTicket {
    fn from(ticket: iroh_tickets::endpoint::EndpointTicket) -> Self {
        EndpointTicket(ticket)
    }
}

impl std::fmt::Display for EndpointTicket {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[uniffi::export]
impl EndpointTicket {




    #[uniffi::constructor]
    pub fn from_addr(addr: &EndpointAddr) -> Result<Self, IrohError> {
        let inner: iroh::EndpointAddr = addr.clone().try_into()?;
        Ok(iroh_tickets::endpoint::EndpointTicket::new(inner).into())
    }


    #[uniffi::constructor]
    pub fn from_string(str: String) -> Result<Self, IrohError> {
        let ticket = iroh_tickets::endpoint::EndpointTicket::decode_string(&str)?;
        Ok(EndpointTicket(ticket))
    }


    pub fn endpoint_addr(&self) -> Arc<EndpointAddr> {
        let addr = self.0.endpoint_addr().clone();
        Arc::new(addr.into())
    }
}
