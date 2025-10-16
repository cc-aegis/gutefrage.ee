FROM rust:alpine AS builder

RUN apk add openssl-dev openssl-libs-static musl-dev

WORKDIR /usr/app/
COPY Cargo.toml ./
RUN mkdir ./src
RUN echo 'fn main() { println!("Dummy!"); }' > ./src/main.rs
RUN cargo build --release
COPY ./src ./src
RUN touch -a -m ./src/main.rs && cargo build --release

FROM rust:alpine AS production

COPY --from=builder /usr/app/target/release/backend .

EXPOSE 8000

CMD ["./backend"]

