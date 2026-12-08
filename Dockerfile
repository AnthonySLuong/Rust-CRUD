FROM rust:1-bookworm AS builder
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release --locked

FROM gcr.io/distroless/cc-debian12:nonroot
LABEL authors="anthonyluong"
COPY --from=builder /app/target/release/rust-crud-api /rust-crud-api
USER nonroot
EXPOSE 80
CMD ["/rust-crud-api"]
