# Test-only runtime; no X server, XWayland or compiler.
FROM ubuntu@sha256:562111b88caa79c71391c0c4d3c2114a7d5c35915c20561fd893cb1e07929e6b
COPY ci/install-apt.sh /tmp/install-apt.sh
RUN bash /tmp/install-apt.sh \
    libxkbcommon0 libwayland-client0 libwayland-cursor0 libfontconfig1 \
    fonts-dejavu-core sway grim jq imagemagick \
    && rm -rf /var/lib/apt/lists/* /tmp/install-apt.sh
