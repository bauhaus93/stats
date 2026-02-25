FROM rust:latest as builder

WORKDIR /usr/src/stats_server
COPY . .

RUN cargo install --path .

FROM debian:trixie-slim
RUN apt-get update && \
	apt-get install -y gcc && \
	rm -rf /var/lib/apt/lists/*
COPY --from=builder /usr/local/cargo/bin/server /usr/local/bin/stats_server
ENV RUST_LOG=info
CMD ["stats_server"]
