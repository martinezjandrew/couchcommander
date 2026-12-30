# Same Ubuntu as the mini PC, so what is built here runs there
FROM ubuntu:24.04
RUN apt-get update && apt-get install -y --no-install-recommends build-essential ca-certificates curl git \
    && rm -rf /var/lib/apt/lists/*
RUN curl -fsSL https://sh.rustup.rs | sh -s -- -y --profile minimal --component rustfmt
ENV PATH="/root/.cargo/bin:$PATH"
COPY run.sh /run.sh
CMD ["sh", "/run.sh"]
