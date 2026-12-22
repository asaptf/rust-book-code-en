# The board image. It's built from the workspace root:
#   docker build -f showboard/Dockerfile -t showboard .
# The root is needed because Cargo.lock and the workspace manifest are there.

# The build. On Alpine, Rust builds for musl by default: the binary is static and needs
# no libc in the image. The Rust version here is the same as in rust-toolchain.toml.
FROM rust:1.100-alpine AS build
WORKDIR /src
COPY . .
# The registry cache and target live between builds but don't end up in image layers.
# That's why we copy the binary out of target in the same RUN.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked -p showboard \
    && cp target/release/showboard /showboard

# Runtime: an empty image, only the binary and the film list. No shell, no package manager.
FROM scratch
COPY --from=build /showboard /showboard
COPY showboard/data/films.json /data/films.json
# 127.0.0.1 inside a container can't be reached from outside, so we listen on all addresses.
ENV SHOWBOARD_ADDR=0.0.0.0:8080 SHOWBOARD_FILMS=/data/films.json
# There's no /etc/passwd in scratch, so the user is given as a number.
USER 10001:10001
EXPOSE 8080
ENTRYPOINT ["/showboard"]
