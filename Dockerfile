FROM --platform=$BUILDPLATFORM node:22-bookworm-slim@sha256:c88745c2d38bc82ba20d2bdfdb18423b1d2b8968dbcfc6dbae140044ed14b31e AS web
WORKDIR /web
COPY web/package.json web/package-lock.json ./
RUN npm ci --ignore-scripts
COPY web ./
RUN npm run build

# Hide our version number, because every release changes it and the dependencies don't depend on it.
FROM rust:1.97-slim-bookworm@sha256:2775a09d208ff0d7c1f50490c45b62db929e87ba1dcbc3f2132ac71a704bcdd3 AS manifests
WORKDIR /build
COPY Cargo.toml Cargo.lock ./
RUN sed -i '/^name = "papfit"$/{n;s/^version = .*/version = "0.0.0"/}' Cargo.toml Cargo.lock

# Build the dependencies on their own first, so that they stay cached when only our code changes.
FROM rust:1.97-slim-bookworm@sha256:2775a09d208ff0d7c1f50490c45b62db929e87ba1dcbc3f2132ac71a704bcdd3 AS dependencies
WORKDIR /build
COPY --from=manifests /build ./
RUN mkdir src && echo 'fn main() {}' > src/main.rs && touch src/lib.rs \
	&& cargo build --release --locked && rm -r src

FROM dependencies AS server
COPY Cargo.toml Cargo.lock build.rs ./
COPY migrations migrations
COPY foods foods
COPY src src
COPY --from=web /web/build web/build
RUN touch src/main.rs src/lib.rs && cargo build --release --locked && mkdir /data

FROM gcr.io/distroless/cc-debian12:nonroot@sha256:9dac0a79194e45a7da0158a9c6da57b217585af0786db3845d1f0ec1a0dd182f
COPY --from=server /build/target/release/papfit /usr/local/bin/papfit
COPY --from=server --chown=nonroot:nonroot /data /data
ENV PAPFIT_DATA_DIR=/data PAPFIT_LISTEN=0.0.0.0:8080
EXPOSE 8080
HEALTHCHECK --interval=30s --timeout=6s --start-period=30s --start-interval=1s \
	CMD ["papfit", "healthcheck"]
ENTRYPOINT ["papfit"]
CMD ["serve"]
