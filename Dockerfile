# syntax=docker/dockerfile:1.7
#
# The browser build of the gallery, served by Caddy on port 8080 as a non-root user.
#
#   docker build --build-context zgui-editor=../zgui-editor -t zgui-gallery .
#   docker run --rm -p 8080:8080 zgui-gallery
#
# The zgui crates come from their git sources in Cargo.toml (.cargo/config.toml with the local
# path patches is not sent to the build), so the image is built against their current upstream.
# The exception is zgui-editor: the gallery needs changes that are only in the local checkout, so
# it comes from the `zgui-editor` build context.

ARG RUST_TOOLCHAIN=nightly-2026-09-26
ARG TRUNK_VERSION=0.22.2

FROM rust:1-slim-trixie AS build
ARG RUST_TOOLCHAIN
ARG TRUNK_VERSION

# clang and llvm-ar build the C tree-sitter grammars for wasm32; python3 is used by scripts/web.sh.
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates curl git clang llvm python3 brotli \
 && rm -rf /var/lib/apt/lists/*

# rust-src: the standard library is rebuilt for size (below).
RUN rustup toolchain install "$RUST_TOOLCHAIN" --profile minimal --component rust-src \
    --target wasm32-unknown-unknown \
 && rustup default "$RUST_TOOLCHAIN"

RUN curl -fsSL "https://github.com/trunk-rs/trunk/releases/download/v${TRUNK_VERSION}/trunk-x86_64-unknown-linux-gnu.tar.gz" \
    | tar -xz -C /usr/local/bin trunk

ENV CARGO_NET_GIT_FETCH_WITH_CLI=true
WORKDIR /src
COPY . .

COPY --from=zgui-editor Cargo.toml README.md /deps/zgui-editor/
COPY --from=zgui-editor src /deps/zgui-editor/src
COPY --from=zgui-editor examples /deps/zgui-editor/examples
COPY --from=zgui-editor tests /deps/zgui-editor/tests
RUN mkdir -p .cargo && printf '%s\n' \
    '[patch."https://github.com/zortax/zgui-editor"]' \
    'zgui-editor = { path = "/deps/zgui-editor" }' > .cargo/config.toml

# The standard library is built with the `web` profile and its size-optimised code paths instead
# of the prebuilt one. wasm-opt runs inside Trunk (index.html), which keeps the file hash and the
# integrity attribute right. dist/ is outside the cached target/, so it stays in the layer.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    --mount=type=cache,target=/src/target \
    --mount=type=cache,target=/root/.cache/trunk \
    CARGO_UNSTABLE_BUILD_STD=std,panic_abort \
    CARGO_UNSTABLE_BUILD_STD_FEATURES=optimize_for_size \
    scripts/web.sh build --release \
 && rm -f dist/.trunk-lock \
 && brotli -q 11 -k dist/*.wasm dist/*.js dist/*.html \
 && gzip -9 -k dist/*.wasm dist/*.js dist/*.html


FROM caddy:2-alpine

# Caddy carries a file capability to bind low ports. Port 8080 does not need it, and a container
# with all capabilities dropped cannot start a binary that has one.
RUN apk add --no-cache --virtual .setcap libcap \
 && setcap -r /usr/bin/caddy \
 && apk del .setcap

COPY <<'EOF' /etc/caddy/Caddyfile
{
	admin off
	persist_config off
	auto_https off
}

:8080 {
	root * /srv

	# The page has no icon; the browser asks for one anyway.
	respond /favicon.ico 204

	# Trunk puts a content hash in these file names.
	@hashed path *.wasm *.js
	header @hashed Cache-Control "public, max-age=31536000, immutable"
	@unhashed not path *.wasm *.js
	header @unhashed Cache-Control "no-cache"

	# Files are compressed at build time; the wasm module is large.
	file_server {
		precompressed br gzip
	}
}
EOF

COPY --from=build /src/dist/ /srv/
USER 1000:1000
EXPOSE 8080
