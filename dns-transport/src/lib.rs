//! All the DNS transport types.

mod auto;
pub use self::auto::AutoTransport;

mod udp;
pub use self::udp::UdpTransport;

mod tcp;
pub use self::tcp::TcpTransport;

mod tls;
pub use self::tls::TlsTransport;

mod https;
pub use self::https::HttpsTransport;

mod error;

#[cfg(any(feature = "with_tls", feature = "with_https"))]
mod tls_stream;

pub use self::error::Error;

/// The trait implemented by all transport types.
pub trait Transport {
    /// Convert the request to bytes, send it over the network, wait for a
    /// response, deserialise it from bytes, and return it, asynchronously.
    ///
    /// # Errors
    ///
    /// Returns an `Error` error if there’s an I/O error sending or
    /// receiving data, or the DNS packet in the response contained invalid
    /// bytes and failed to parse, or if there was a protocol-level error for
    /// the TLS and HTTPS transports.
    fn send(&self, request: &dns::Request) -> Result<dns::Response, Error>;
}

/// The **Generic transport**, Allows easier passthrough of data to other transports
///
/// # References
///
/// - [RFC 1035 §4.2.2](https://tools.ietf.org/html/rfc1035) — Domain Names,
///   Implementation and Specification (November 1987)
/// - [RFC 7766](https://tools.ietf.org/html/rfc1035) — DNS Transport over
///   TCP, Implementation Requirements (March 2016)
#[derive(Clone, Debug)]
pub struct GenericTransport {
    /// The ** Address ** will be used as the ip v4/v6 address in **TCP, UDP and TLS** it will be used as the **URL** in DOH
    pub address: String,

    /// Specifies sending queries to non standard ports when necessary
    pub port_num: u16,
}
