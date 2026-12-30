# Demo

A pretend living room: a TV, an HDMI switch, a projector and an infrared sender, all
in one Docker container. The hub, the remote and Firefox in it are the real ones.

On Windows, double-click `start-demo.bat`. Anywhere else:

    docker compose -f docker-compose.dev.yml up -d --build demo

- **Living room:** http://localhost:8766
- **Your phone:** http://YOUR-COMPUTER-IP:8800, on the same network
- **Only the TV:** http://localhost:8090

Apps you add and services you sign in to stay when you rebuild it. To forget them:
`docker compose -f docker-compose.dev.yml down -v`.

| | |
|---|---|
| `Dockerfile`, `start.sh` | The container, and what starts in it |
| `room.py`, `room.html` | The living room, and a stand-in for the infrared sender |
| `config.json` | The devices the hub finds there |

There is no GeForce NOW in here, and video is drawn by the processor, so it stutters.
