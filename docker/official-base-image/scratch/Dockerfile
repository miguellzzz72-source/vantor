FROM rust:1.83.0 AS builder

RUN apt update && update-ca-certificates


FROM scratch

ARG VANTOR_SERVER_BINARY

COPY ${VANTOR_SERVER_BINARY} /vantor-server

COPY --from=builder /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/ca-certificates.crt

CMD ["/vantor-server"]