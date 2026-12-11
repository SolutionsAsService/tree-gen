# Tree Gen on Shadw: runs the prebuilt static binary (bin/tree-gen) in a container. Shadw builds a repo with a root
# Dockerfile with podman and takes the port from EXPOSE; every FROM is fully qualified (short-name-mode=enforcing).
# The server reads resources/views at run time and serves public/, so both ship in the image next to the binary.
# Rebuild bin/tree-gen and public/build as the README says, then commit them.
FROM docker.io/library/debian:bookworm-slim

RUN apt-get update -qq \
 && apt-get install -y --no-install-recommends ca-certificates curl \
 && rm -rf /var/lib/apt/lists/* \
 && useradd --system --home-dir /app --no-create-home app

WORKDIR /app
COPY bin/tree-gen /app/bin/tree-gen
COPY public /app/public
COPY resources /app/resources
COPY storage /app/storage
RUN chmod 755 /app/bin/tree-gen && chown -R app /app/storage

ENV LARAVEL_CLOUD=1 \
    SERVER_HOST=0.0.0.0 \
    APP_ENV=production \
    APP_DEBUG=false \
    APP_URL=https://tree-gen.shadw.app \
    APP_NAME="Tree Gen" \
    LOG_CHANNEL=stderr \
    SESSION_DRIVER=cookie \
    INERTIA_SSR=false \
    PORT=3000

USER app
EXPOSE 3000
HEALTHCHECK --interval=30s --timeout=5s --start-period=10s CMD curl -fsS -H "Host: tree-gen.shadw.app" "http://127.0.0.1:${PORT}/api/tree.png" -o /dev/null || exit 1
CMD ["/app/bin/tree-gen"]
