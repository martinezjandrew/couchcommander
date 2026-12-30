# syntax=docker/dockerfile:1
FROM rust:1-slim-trixie AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY shared/ shared/
COPY hub/ hub/
COPY remote/ remote/
# The caches stay between builds, so only the first one is slow
RUN --mount=type=cache,target=/usr/local/cargo/registry --mount=type=cache,target=/src/target \
    cargo build --release --locked && cp target/release/couch-hub target/release/couch-remote /usr/local/bin/

FROM debian:trixie-slim
# A small real desktop (XFCE), Firefox, and a way to see it in a browser tab
RUN apt-get update && apt-get install -y --no-install-recommends \
      tigervnc-standalone-server novnc websockify dbus-x11 xdotool xkbset python3 \
      xfce4-session xfwm4 xfdesktop4 xfce4-panel xfce4-settings xfce4-terminal \
      thunar adwaita-icon-theme fonts-dejavu-core firefox-esr \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=build /usr/local/bin/couch-hub /usr/local/bin/couch-remote /usr/local/bin/
COPY install.sh ./
COPY hub/ hub/
COPY demo/ demo/
# Windows can turn line endings into CRLF, which sh rejects
RUN sed -i 's/\r$//' install.sh demo/start.sh \
    && sh install.sh --browser \
    && cp demo/desktop.html /usr/share/novnc/ \
    && mkdir -p /tmp/.X11-unix && chmod 1777 /tmp/.X11-unix \
    && useradd -m demo
USER demo
ENV HOME=/home/demo COUCH_HUB_HOST=0.0.0.0
# These belong to this user, so the volumes for them do too
RUN mkdir -p /home/demo/.config/couchcommander /home/demo/.config/mozilla
EXPOSE 6080 8090 8800 8766
CMD ["sh", "demo/start.sh"]
