# Test-only runtime, no compiler headers or development toolchain.
FROM ubuntu@sha256:562111b88caa79c71391c0c4d3c2114a7d5c35915c20561fd893cb1e07929e6b
RUN apt-get update && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
    libxkbcommon0 libxkbcommon-x11-0 libwayland-client0 libwayland-cursor0 \
    libx11-6 libx11-xcb1 libxcb1 libxcursor1 libxi6 libxrandr2 libxinerama1 \
    libxcb-render0 libxcb-shm0 libxcb-xfixes0 libfontconfig1 \
    fonts-dejavu-core xvfb xauth xdotool imagemagick \
    && rm -rf /var/lib/apt/lists/*
