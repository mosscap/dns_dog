# DOG - rust alternative to dig

**dog** is a command-line DNS client, like `dig`. It has colourful output, understands normal command-line argument syntax, supports the DNS-over-TLS and DNS-over-HTTPS protocols, and can emit JSON.

> [!NOTE]
>
> This is a combination from the original [dog](https://github.com/ogham/dog), the fork [doge](https://github.com/Dj-Codeman/doge) and enhancements as eg.: fewer/newer dependencies, smaller alpine-based container image, ... and a lot of clippy fixes.

## Examples

```
dog example.net                          Query a domain using default settings
dog example.net MX                       ...looking up MX records instead
dog example.net MX @1.1.1.1              ...using a specific nameserver instead
dog example.net MX @1.1.1.1 -T           ...using TCP rather than UDP
dog exapple.net MX @1.1.1.1 -p 69        ...using a nonstandard port
dog -q example.net -t MX -n 1.1.1.1 -T   As above, but using explicit arguments
```

## Command-line options

### Query options

```
<arguments>              Human-readable host names, nameservers, types, or classes
-q, --query=HOST         Host name or domain name to query
-t, --type=TYPE          Type of the DNS record being queried (A, MX, NS...)
-n, --nameserver=ADDR    Address of the nameserver to send packets to
-p, --port=PORT          Port options for sending queries on nonstandard ports
--class=CLASS            Network class of the DNS record being queried (IN, CH, HS)
```

### Sending options

```
--edns=SETTING           Whether to OPT in to EDNS (disable, hide, show)
--txid=NUMBER            Set the transaction ID to a specific value
-Z=TWEAKS                Set uncommon protocol-level tweaks
```

### Protocol options

```
-U, --udp                Use the DNS protocol over UDP
-T, --tcp                Use the DNS protocol over TCP
-S, --tls                Use the DNS-over-TLS protocol
-H, --https              Use the DNS-over-HTTPS protocol
```

### Output options

```
-1, --short              Short mode: display nothing but the first result
-J, --json               Display the output as JSON
--color, --colour=WHEN   When to colourise the output (always, automatic, never)
--seconds                Do not format durations, display them as seconds
--time                   Print how long the response took to arrive
```

## Development

### Cargo

Setup [Rust](https://rust-lang.org/) via eg.: [rustup](https://rustup.rs/) or with the package manager of your choice. Depending on the build features, the following dependencies may be needed `make` `openssl-dev` `openssl-libs-static`, `perl`, ...

```shell
# check code
cargo clippy
# check updates
cargo update --verbose --dry-run
# run tests
cargo test
# build release
cargo build --release
# format code
cargo +nightly fmt
```

### Docker/Podman

To build the container image of dog, you can use Docker or Podman:<br/>
`podman build -t dog .`

You can then run it using the following command:<br/>
`podman run -it --rm dog`

To run dog directly, you can then define the following alias:<br/>
`alias dog="podman run -it --rm dog"`

## License

dog’s source code is licensed under the European Union Public Licence.
