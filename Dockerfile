FROM rust:1.88.0 AS building
WORKDIR /usr/src

RUN apt-get update && apt-get install -y ca-certificates pkg-config cmake && update-ca-certificates

COPY ./Cargo.toml ./Cargo.lock /usr/src/backend/

WORKDIR /usr/src/backend

COPY ./src /usr/src/backend/src/

RUN touch /usr/src/backend/src/main.rs

RUN cargo build --release

FROM debian:stable-slim
ENV TZ="America/Sao_Paulo"

COPY --from=building /usr/src/backend/target/release/backend/ /usr/local/bin
COPY ./.env /usr/local/bin
WORKDIR /usr/local/bin

EXPOSE 9999

ENTRYPOINT ["backend"]
