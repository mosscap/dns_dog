# Build
FROM docker.io/rust:alpine as build

WORKDIR /build

RUN --mount=type=cache,target=/etc/apk/cache \
    apk add --update-cache
# feature with_nativetls
RUN --mount=type=cache,target=/etc/apk/cache \
    apk add make openssl-dev openssl-libs-static

COPY ./man /build/man
COPY ./build.rs ./Cargo.toml /build/
COPY ./dns /build/dns
COPY ./dns-transport /build/dns-transport
COPY ./src /build/src

RUN cargo build --release

# Image base
FROM docker.io/alpine:3 as base
# Update base
RUN --mount=type=cache,target=/etc/apk/cache \
    apk upgrade
# Install dependencies
RUN --mount=type=cache,target=/etc/apk/cache \
    apk add ca-certificates

# Install binary
COPY --from=build /build/target/release/dog /bin/dog

ENTRYPOINT ["/bin/dog"]
