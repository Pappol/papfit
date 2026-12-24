FROM --platform=$BUILDPLATFORM node:22-bookworm-slim AS web
WORKDIR /web
COPY web/package.json web/package-lock.json ./
RUN npm ci
COPY web ./
RUN npm run build

# Hide our version number, because every release changes it and the dependencies don't depend on it.
FROM rust:1.97-slim-bookworm AS manifests
WORKDIR /build
COPY Cargo.toml Cargo.lock ./
RUN sed -i '/^name = "papfit"$/{n;s/^version = .*/version = "0.0.0"/}' Cargo.toml Cargo.lock

# Build the dependencies on their own first, so that they stay cached when only our code changes.
FROM rust:1.97-slim-bookworm AS dependencies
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

FROM gcr.io/distroless/cc-debian12:nonroot
COPY --from=server /build/target/release/papfit /usr/local/bin/papfit
COPY --from=server --chown=nonroot:nonroot /data /data
ENV PAPFIT_DATA_DIR=/data PAPFIT_LISTEN=0.0.0.0:8080
EXPOSE 8080
HEALTHCHECK --interval=30s --timeout=6s --start-period=30s --start-interval=1s \
	CMD ["papfit", "healthcheck"]
ENTRYPOINT ["papfit"]
CMD ["serve"]
