FROM rust:1.66 as builder
WORKDIR /usr/src/lumen
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
COPY --from=builder /usr/src/lumen/target/release/lumen-server /usr/local/bin/lumen-server
EXPOSE 8080
CMD ["/usr/local/bin/lumen-server"]
