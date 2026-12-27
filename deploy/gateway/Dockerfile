# The gateway's image: the release's own signed programs on a small Debian.
# `release.yml` (`server-image`) builds it on a tag, from a directory with
# `programs/` (out of the signed archive), `LICENSE` and `NOTICE`; nothing is
# compiled here.
ARG BASE=debian:trixie-slim@sha256:faa19aad47c2bab02ff384beff2e98af8a452d6a089015a639b502e123d48979
FROM ${BASE}

# `libsecret-1` is linked by every program that may keep a password; the
# certificates are for GitHub and Baylee Central.
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates libsecret-1-0 \
 && rm -rf /var/lib/apt/lists/* \
 && groupadd --gid 10001 baylee \
 && useradd --uid 10001 --gid baylee --no-create-home --home-dir /var/lib/baylee --shell /usr/sbin/nologin baylee \
 && install -d -m 0700 -o baylee -g baylee /var/lib/baylee

COPY --chmod=0755 programs/ /opt/baylee/
COPY LICENSE NOTICE /opt/baylee/

# In a container the port is open to the container's network; compose
# publishes it on the machine's own loopback.
ENV BAYLEE_BIND=0.0.0.0 \
    BAYLEE_STATE_DIR=/var/lib/baylee \
    HOME=/var/lib/baylee

USER baylee
WORKDIR /var/lib/baylee
VOLUME /var/lib/baylee
EXPOSE 28766
ENTRYPOINT ["/opt/baylee/baylee-gateway"]
