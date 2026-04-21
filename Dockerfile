# docker build -t bryrmiginte/atlas:latest .
# docker push bryrmiginte/atlas:latest

# docker run -p 3000:3000 bryrmiginte/atlas:latest

FROM rust:1.95-slim AS builder
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release

FROM debian:stable
WORKDIR /app
COPY --from=builder /app/target/release/atlas ./atlas
RUN useradd -m atlas && mkdir /app/storage && chown -R atlas:atlas /app
USER atlas
EXPOSE 3000
CMD ["./atlas"]