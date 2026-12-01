# Test-only image; installation is outside the network-isolated test run.
FROM ubuntu@sha256:562111b88caa79c71391c0c4d3c2114a7d5c35915c20561fd893cb1e07929e6b
RUN apt-get update && apt-get install -y --no-install-recommends \
    libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libx11-dev \
    libxcb1-dev libfontconfig1-dev fonts-dejavu-core xvfb xauth xdotool \
    imagemagick && rm -rf /var/lib/apt/lists/*
