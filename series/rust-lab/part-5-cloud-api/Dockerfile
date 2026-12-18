# syntax=docker/dockerfile:1
# ---- Build stage: full Rust toolchain (large, thrown away) ----
FROM rust:1.100-slim-trixie AS build
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release --locked

# ---- Runtime stage: no shell, no package manager, non-root ----
# cc-debian13 matches the trixie (Debian 13) glibc used to build
FROM gcr.io/distroless/cc-debian13:nonroot
COPY --from=build /app/target/release/notes-api /notes-api
ENV PORT=8080
EXPOSE 8080
USER 65532:65532   # "nonroot" as a number: Kubernetes runAsNonRoot needs a numeric user
ENTRYPOINT ["/notes-api"]
