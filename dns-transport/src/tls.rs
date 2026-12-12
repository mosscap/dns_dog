use crate::GenericTransport;
use dns::{Request, Response};
use super::{Error, Transport};

#[cfg(feature = "with_tls")]
use std::io::Write;
#[cfg(feature = "with_tls")]
use log::{debug, info};
#[cfg(feature = "with_tls")]
use super::tls_stream::TlsStream;
#[cfg(feature = "with_tls")]
use super::TcpTransport;

/// The **TLS transport**, which sends DNS wire data using TCP through an
/// encrypted TLS connection.
pub struct TlsTransport {
    addr: String,
    port: u16,
}

impl TlsTransport {
    /// Creates a new TLS transport that connects to the given host.
    pub fn new(addr: GenericTransport) -> Self {
        if addr.port_num != 0 {
            Self {
                addr: addr.address,
                port: addr.port_num,
            }
        } else {
            Self {
                addr: addr.address,
                port: 853,
            }
        }
    }
}

impl Transport for TlsTransport {
    #[cfg(feature = "with_tls")]
    fn send(&self, request: &Request) -> Result<Response, Error> {
        info!("Opening TLS socket");

        let domain = self.sni_domain();
        info!("Connecting using domain {:?}", domain);
        // communicate that the port must EXPLICITLY BE SEPARATE
        let mut stream = Self::stream(&self.addr, self.port)?;

        debug!("Connected");

        // The message is prepended with the length when sent over TCP,
        // so the server knows how long it is (RFC 1035 §4.2.2)
        let mut bytes_to_send = request.to_bytes().expect("failed to serialize request");
        TcpTransport::prefix_with_length(&mut bytes_to_send);

        info!(
            "Sending {} bytes of data to {} over TLS",
            bytes_to_send.len(),
            self.addr
        );
        stream.write_all(&bytes_to_send)?;
        debug!("Wrote all bytes");

        let read_bytes = TcpTransport::length_prefixed_read(&mut stream)?;
        let response = Response::from_bytes(&read_bytes)?;
        Ok(response)
    }

    #[cfg(not(feature = "with_tls"))]
    fn send(&self, _request: &Request) -> Result<Response, Error> {
        unreachable!("TLS feature disabled")
    }
}

impl TlsTransport {
    #[cfg(feature = "with_tls")]
    fn sni_domain(&self) -> &str {
        if let Some(colon_index) = self.addr.find(':') {
            &self.addr[..colon_index]
        } else {
            &self.addr[..]
        }
    }
}
