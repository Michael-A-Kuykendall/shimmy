#!/usr/bin/env bash
# Validate the same licensed amd64 payload and entrypoint as docker-publish.
set -euo pipefail
context=$(mktemp -d)
trap 'rm -rf -- "$context"' EXIT
python3 .github/scripts/container_distribution.py prepare --arch amd64 --context "$context"
image=$(docker build --quiet -f deploy/Dockerfile "$context")
docker run --rm "$image" --version
