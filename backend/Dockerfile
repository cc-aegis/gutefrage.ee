FROM registry.gitlab.cs.ut.ee/devops/teams/vertikal-rotierender-fisch/gutefrage.ee/rust:alpine AS dependencies

RUN apk add openssl-dev openssl-libs-static musl-dev

WORKDIR /usr/app/
COPY Cargo.toml ./
COPY migration/Cargo.toml ./migration/.

#cache dependencies
RUN mkdir ./src/ && mkdir -p ./migration/src
RUN echo 'fn main() { println!("Dummy!"); }' > ./src/main.rs
RUN echo 'fn main() { println!("Dummy!"); }' > ./migration/src/lib.rs
RUN echo 'fn main() { println!("Dummy!"); }' > ./migration/src/main.rs
RUN cargo build --release

FROM dependencies AS builder

COPY ./src ./src
COPY ./migration/src ./migration/src
RUN touch -am ./src/main.rs && touch -am ./migration/src/*.rs
RUN cargo build --release

FROM registry.gitlab.cs.ut.ee/devops/teams/vertikal-rotierender-fisch/gutefrage.ee/rust:alpine AS production

COPY --from=builder /usr/app/target/release/backend .
ENV ROCKET_ADDRESS=0.0.0.0
EXPOSE 8000

CMD ["./backend"]

