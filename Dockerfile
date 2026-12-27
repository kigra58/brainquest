FROM rust:1-bookworm AS build
WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
RUN useradd -r -u 10001 app && mkdir -p /app/data && chown app /app/data
WORKDIR /app
COPY --from=build /app/target/release/brainquest ./
COPY --from=build /app/static ./static
USER app
ENV BIND_ADDR=0.0.0.0:3000 DATABASE_URL=sqlite://data/brainquest.db
EXPOSE 3000
CMD ["./brainquest"]
