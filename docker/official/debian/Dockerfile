FROM debian:stable-slim

ENV DEBIAN_FRONTEND=noninteractive
ENV LANG=en_US.UTF-8
ENV LANGUAGE=en_US.UTF-8
ENV PROJECT_HOME=/app
ARG USER_NAME=axum_user

RUN apt-get update --no-install-recommends \
  && apt-get install --no-install-recommends --yes \
    tini \
    passwd \
    ca-certificates tzdata curl \
  \
  && groupadd --system ${USER_NAME} \
  && useradd --system --gid ${USER_NAME} --no-create-home ${USER_NAME} \
  \
  && mkdir -p ${PROJECT_HOME} \
  && chown -R ${USER_NAME}:${USER_NAME} ${PROJECT_HOME} \
  \
  && rm -rf /var/lib/apt/lists/* \
  && apt-get autoremove -y \
  && apt-get clean

WORKDIR ${PROJECT_HOME}

ARG VANTOR_SERVER_BINARY

COPY ${VANTOR_SERVER_BINARY} /usr/local/bin/vantor-server

RUN chmod +x /usr/local/bin/vantor-server \
  && chown ${USER_NAME}:${USER_NAME} /usr/local/bin/vantor-server


USER ${USER_NAME}

ENTRYPOINT ["/usr/bin/tini", "--"]
CMD ["/usr/local/bin/vantor-server"]