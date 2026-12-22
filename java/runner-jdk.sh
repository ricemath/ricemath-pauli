#!/usr/bin/env bash
# Hosted runners expose their installed JDKs; no setup action or download is needed.
set -euo pipefail
if [[ "${RUNNER_ARCH:?}" == ARM64 ]]; then jdk=JAVA_HOME_25_ARM64; else jdk=JAVA_HOME_25_X64; fi
[[ -n "${!jdk:-}" ]] || { echo "Runner requires JDK 25 ($jdk)" >&2; exit 1; }
echo "JAVA_HOME=${!jdk}" >> "$GITHUB_ENV"
echo "${!jdk}/bin" >> "$GITHUB_PATH"
