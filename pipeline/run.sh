#!/bin/sh
# Runs inside the container: gets one commit, builds it, saves the result.
# http://storage.internal is answered by our Worker, which puts the file in R2.
CODE=0
mkdir -p /work && cd /work || exit 1
timeout 12m sh -ec '
  git init -q .
  git fetch -q --depth 1 "$REPO" "$COMMIT"
  git checkout -q FETCH_HEAD
  sh pipeline/build.sh
' > /tmp/log.txt 2>&1 || CODE=$?
if [ $CODE = 0 ]; then
  curl -fsS --retry 3 -T apps/target/couchcommander.tar.gz "http://storage.internal/couchcommander.tar.gz" >> /tmp/log.txt 2>&1 || CODE=$?
fi
tail -n 40 /tmp/log.txt
curl -fsS --retry 3 -T /tmp/log.txt "http://storage.internal/log.txt"
exit $CODE
