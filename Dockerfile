# syntax=docker/dockerfile:1.7
#
# The browser build of the gallery, served by nginx on port 8080 as a non-root user.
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
 && apt-get install -y --no-install-recommends ca-certificates curl git clang llvm python3 \
 && rm -rf /var/lib/apt/lists/*

RUN rustup toolchain install "$RUST_TOOLCHAIN" --profile minimal --target wasm32-unknown-unknown \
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

# dist/ is outside the cached target/, so it stays in the layer.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    --mount=type=cache,target=/src/target \
    --mount=type=cache,target=/root/.cache/trunk \
    scripts/web.sh build --release \
 && gzip -9 -k dist/*.wasm dist/*.js dist/*.html


FROM nginxinc/nginx-unprivileged:stable-alpine

COPY <<'EOF' /etc/nginx/conf.d/default.conf
server {
    listen 8080;
    server_name _;
    root /usr/share/nginx/html;

    # Files are gzipped at build time; the wasm module is large.
    gzip_static on;

    location = /index.html {
        add_header Cache-Control "no-cache";
    }

    # Trunk puts a content hash in these file names.
    location ~* \.(wasm|js)$ {
        add_header Cache-Control "public, max-age=31536000, immutable";
    }

    location / {
        add_header Cache-Control "no-cache";
        try_files $uri $uri/ /index.html;
    }
}
EOF

COPY --from=build /src/dist/ /usr/share/nginx/html/
EXPOSE 8080
