FROM node:alpine as builderNode
WORKDIR /ramos-realty-web
ADD . /ramos-realty-web
RUN npm install -g terser
RUN find ./src/public/js -name "*.js" -exec sh -c 'for file do out="dist/${file#src/}"; mkdir -p "$(dirname "$out")"; terser "$file" --compress --output "$out"; done' sh {} +

FROM rust:latest as builder
WORKDIR /ramos-realty-web
ADD . /ramos-realty-web
RUN cargo build --release #--bin ramos-realty-web

FROM gcr.io/distroless/cc
COPY --from=builder /ramos-realty-web/target/release/ramos_realty /
COPY --from=builder /ramos-realty-web/.env-production /.env
COPY --from=builder /ramos-realty-web/src/view /src/view
COPY --from=builderNode /ramos-realty-web/src/public/css /src/public/css
COPY --from=builderNode /ramos-realty-web/src/public/images /src/public/images
COPY --from=builderNode /ramos-realty-web/dist/src/public/js /src/public/js

EXPOSE 8090
ENTRYPOINT ["./ramos_realty"]
