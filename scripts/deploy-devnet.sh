#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

if [[ -f "${ROOT_DIR}/.env" ]]; then
  set -a
  # shellcheck disable=SC1091
  source "${ROOT_DIR}/.env"
  set +a
fi

: "${HELIUS_DEVNET_RPC_URL:?Set HELIUS_DEVNET_RPC_URL in .env before deploying.}"

solana config set --url "${HELIUS_DEVNET_RPC_URL}"
NO_DNA=1 anchor build
NO_DNA=1 anchor deploy --provider.cluster "${HELIUS_DEVNET_RPC_URL}"
NO_DNA=1 anchor keys list

