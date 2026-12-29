# Build
FROM rust:1-bookworm AS build
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release

# Runtime
FROM debian:bookworm-slim
WORKDIR /app
COPY --from=build /app/target/release/smartbookcabinet .
COPY public ./public
EXPOSE 8080
CMD ["./smartbookcabinet"]
