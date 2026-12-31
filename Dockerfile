# Stage 1: Compile the Rust app in fast release mode
FROM rust:slim-bookworm AS builder
WORKDIR /app
COPY . .
RUN cargo build --release

# Stage 2: Tiny runtime image containing only the compiled binary
FROM debian:bookworm-slim
WORKDIR /app
COPY --from=builder /app/target/release/float /usr/local/bin/float
EXPOSE 8080
CMD ["float"]