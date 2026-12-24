# iec60870-5-interop adapter for OpenMUC j60870.
#
# Build from the repository root:
#   docker build -f adapters/iec104/openmuc/Dockerfile -t iec60870-5-interop-iec104-openmuc:dev .
#
# j60870 is GPL-3.0. The adapter links it, so the adapter jar and this image
# are distributed under GPL-3.0 as well; see THIRD_PARTY_NOTICES.md. The j60870
# version is pinned below (J60870_VERSION) and mirrored in pom.xml and
# versions.yaml.

# Where the base images come from. They are pinned by digest, so a mirror of
# Docker Hub serves exactly the same images; CI uses one to stay clear of
# Docker Hub's pull rate limit (see the Makefile).
ARG BASE_REGISTRY=docker.io/library
ARG MAVEN_DIGEST=sha256:93b8a14ea2f412782e4e842651273b4d903e35cc496284f178fbbe2d67d00976
ARG JRE_DIGEST=sha256:e1f573688f5faf6da5726c0edc3a52bfd8b160f512532ba3aa5a37a79d5c9ffb

# ---------------------------------------------------------------------------
# Stage 1: build the adapter jar (j60870 and Gson shaded in)
# ---------------------------------------------------------------------------
FROM ${BASE_REGISTRY}/maven:3.9-eclipse-temurin-25@${MAVEN_DIGEST} AS build

# Maven Central answers a busy CI runner with 429 Too Many Requests, at
# times for over an hour (2026-12-10, 2026-12-14). Its artifacts come from
# MAVEN_MIRROR instead, by default Google's mirror of Maven Central
# (adapters/maven-settings.xml). Maven 3.9.16 (resolver 1.9.27) retries 429
# and 503 three times, 5 s apart, by default; give it more and longer waits,
# honouring Retry-After, before scripts/retry.sh repeats the whole build.
# MAVEN_ARGS is read by every mvn call below.
ARG MAVEN_MIRROR=https://maven-central.storage-download.googleapis.com/maven2
ENV MAVEN_MIRROR=${MAVEN_MIRROR}
COPY adapters/maven-settings.xml /root/.m2/settings.xml
ENV MAVEN_ARGS="-Daether.connector.http.retryHandler.count=8 -Daether.connector.http.retryHandler.interval=15000 -Daether.connector.http.retryHandler.intervalMax=120000"

# The release pin. "make candidate-openmuc" overrides it to try another
# upstream version without touching the pin.
ARG J60870_VERSION=1.8.0

WORKDIR /build
COPY adapters/iec104/openmuc/pom.xml .
RUN mvn -B -q -Dj60870.version="${J60870_VERSION}" dependency:go-offline

COPY adapters/iec104/openmuc/src ./src
RUN mvn -B -q -o -Dj60870.version="${J60870_VERSION}" package -DskipTests

# ---------------------------------------------------------------------------
# Stage 2: runtime
# ---------------------------------------------------------------------------
FROM ${BASE_REGISTRY}/eclipse-temurin:25-jre-noble@${JRE_DIGEST} AS runtime

ARG ADAPTER_VERSION=dev

RUN useradd --uid 10001 --no-create-home --shell /usr/sbin/nologin interop \
    && mkdir -p /run/iec60870-5-interop /app /licenses/j60870 \
    && chown interop /run/iec60870-5-interop \
    && printf '%s\n' '#!/bin/sh' \
       'exec java -XX:+UseSerialGC -XX:TieredStopAtLevel=1 -Xshare:auto -jar /app/iec60870-5-interop-iec104-openmuc.jar "$@"' \
       > /usr/local/bin/iec60870-5-interop \
    && chmod +x /usr/local/bin/iec60870-5-interop

COPY --from=build /build/target/iec60870-5-interop-iec104-openmuc.jar /app/iec60870-5-interop-iec104-openmuc.jar
COPY licenses/GPL-3.0.txt /licenses/j60870/COPYING
COPY THIRD_PARTY_NOTICES.md /licenses/THIRD_PARTY_NOTICES.md
COPY fixtures/iec104 /fixtures

ENV ADAPTER_VERSION=${ADAPTER_VERSION}

LABEL org.opencontainers.image.title="iec60870-5-interop-iec104-openmuc" \
      org.opencontainers.image.description="IEC 60870-5-104 reference client and server built on OpenMUC j60870" \
      org.opencontainers.image.source="https://github.com/otfabric/iec60870-5-interop" \
      org.opencontainers.image.licenses="GPL-3.0-or-later" \
      org.opencontainers.image.version="${ADAPTER_VERSION}"

USER interop
EXPOSE 2404

HEALTHCHECK --interval=2s --timeout=2s --start-period=20s --retries=15 \
  CMD test -f /run/iec60870-5-interop/ready

ENTRYPOINT ["/usr/local/bin/iec60870-5-interop"]
CMD ["server"]
