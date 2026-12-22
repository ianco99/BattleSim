FROM rust:1-slim-bookworm AS build
WORKDIR /source
COPY server server
RUN cargo build --release --locked --package api --manifest-path server/Cargo.toml

FROM debian:bookworm-slim
WORKDIR /battlesim
COPY --from=build /source/server/target/release/api api
COPY content content
ENV CONTENT_FOLDER=/battlesim/content
ENV LISTEN_ADDRESS=0.0.0.0:10000
EXPOSE 10000
USER 10001
CMD ["./api"]
