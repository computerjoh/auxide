#!/usr/bin/env bash
# Print workflow outputs only for commits newer than the last published release.
set -Eeuo pipefail

previous="$(gh release view --json tagName --jq .tagName)"
base="$(git rev-parse --verify "refs/tags/${previous}^{commit}")"
if git merge-base --is-ancestor HEAD "${base}"; then
  echo "Already covered by ${previous}. Skipping release." >&2
  exit 0
fi
if ! git merge-base --is-ancestor "${base}" HEAD; then
  echo "Release ${previous} is not in the history of this commit." >&2
  exit 1
fi

# Compare from the final dated release but never parse its date as SemVer.
if [[ "${previous}" =~ ^auxide-[0-9]{4}\.[0-9]{2}\.[0-9]{2}-g[0-9a-f]{12}$ ]]; then
  echo 'version=0.1.0'
elif [[ ! "${previous}" =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
  echo "Unexpected release tag: ${previous}" >&2
  exit 1
fi
echo "previous=${previous}"
