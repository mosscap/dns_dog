use crate::Error;
#[allow(unused)]
use crate::HttpsTransport;
#[allow(unused)]
use crate::TlsTransport;
#[allow(unused)]
use std::net::TcpStream;

#[cfg(any(feature = "with_nativetls", feature = "with_nativetls_vendored"))]
fn stream_nativetls(domain: &str, port: u16) -> Result<native_tls::TlsStream<TcpStream>, Error> {
    let connector = native_tls::TlsConnector::new()?;
    let stream = TcpStream::connect((domain, port))?;
    Ok(connector.connect(domain, stream)?)
}

#[cfg(any(feature = "with_rustls", feature = "with_rustls_native_certs"))]
fn stream_rustls(
    domain: &str,
    port: u16,
) -> Result<rustls::StreamOwned<rustls::ClientConnection, TcpStream>, Error> {
    #[cfg(feature = "with_rustls")]
    let store = rustls::RootCertStore {
        roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
    };

    #[cfg(feature = "with_rustls_native_certs")]
    let mut store = rustls::RootCertStore::empty();
    #[cfg(feature = "with_rustls_native_certs")]
    for cert in rustls_native_certs::load_native_certs().expect("could not load platform certs") {
        store.add(cert).unwrap();
    }

    let config: rustls::ClientConfig = rustls::ClientConfig::builder()
        .with_root_certificates(store)
        .with_no_client_auth();

    let d_clone = String::from(domain);
    let dns_name = rustls::pki_types::ServerName::try_from(d_clone).unwrap();

    let conn = rustls::ClientConnection::new(config.into(), dns_name).unwrap();

    let sock = TcpStream::connect((domain, port))?;
    let tls = rustls::StreamOwned::new(conn, sock);

    Ok(tls)
}

pub trait TlsStream<S: std::io::Read + std::io::Write> {
    fn stream(domain: &str, port: u16) -> Result<S, Error>;
}

#[cfg(not(any(
    feature = "with_nativetls",
    feature = "with_nativetls_vendored",
    feature = "with_rustls",
    feature = "with_rustls_native_certs"
)))]
impl TlsStream<rustls::StreamOwned<rustls::ClientConnection, TcpStream>> for HttpsTransport {
    fn stream(
        domain: &str,
        port: u16,
    ) -> Result<rustls::StreamOwned<rustls::ClientConnection, TcpStream>, Error> {
        unreachable! {"tls/https enabled but no tls implementation provided"};
    }
}
#[cfg(not(any(
    feature = "with_nativetls",
    feature = "with_nativetls_vendored",
    feature = "with_rustls",
    feature = "with_rustls_native_certs"
)))]
impl TlsStream<rustls::StreamOwned<rustls::ClientConnection, TcpStream>> for TlsTransport {
    fn stream(
        domain: &str,
        port: u16,
    ) -> Result<rustls::StreamOwned<rustls::ClientConnection, TcpStream>, Error> {
        unreachable! {"tls/https enabled but no tls implementation provided"};
    }
}

#[cfg(any(feature = "with_nativetls", feature = "with_nativetls_vendored"))]
impl TlsStream<native_tls::TlsStream<TcpStream>> for HttpsTransport {
    fn stream(domain: &str, port: u16) -> Result<native_tls::TlsStream<TcpStream>, Error> {
        stream_nativetls(domain, port)
    }
}

#[cfg(any(feature = "with_nativetls", feature = "with_nativetls_vendored"))]
impl TlsStream<native_tls::TlsStream<TcpStream>> for TlsTransport {
    fn stream(domain: &str, port: u16) -> Result<native_tls::TlsStream<TcpStream>, Error> {
        stream_nativetls(domain, port)
    }
}

#[cfg(any(feature = "with_rustls", feature = "with_rustls_native_certs"))]
impl TlsStream<rustls::StreamOwned<rustls::ClientConnection, TcpStream>> for HttpsTransport {
    fn stream(
        domain: &str,
        port: u16,
    ) -> Result<rustls::StreamOwned<rustls::ClientConnection, TcpStream>, Error> {
        stream_rustls(domain, port)
    }
}
#[cfg(any(feature = "with_rustls", feature = "with_rustls_native_certs"))]
impl TlsStream<rustls::StreamOwned<rustls::ClientConnection, TcpStream>> for TlsTransport {
    fn stream(
        domain: &str,
        port: u16,
    ) -> Result<rustls::StreamOwned<rustls::ClientConnection, TcpStream>, Error> {
        stream_rustls(domain, port)
    }
}
