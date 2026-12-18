#!/bin/sh
# Copyright 2023 Google LLC
#
# Licensed under the Apache License, Version 2.0 (the "License");
# you may not use this file except in compliance with the License.
# You may obtain a copy of the License at
#
#     http://www.apache.org/licenses/LICENSE-2.0
#
# Unless required by applicable law or agreed to in writing, software
# distributed under the License is distributed on an "AS IS" BASIS,
# WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
# See the License for the specific language governing permissions and
# limitations under the License.

set -e
. scripts/log.sh

# This script upgrades all dependencies.

[ -z "$(git status -s)" ] || e "Repository is not clean"
case "$(git branch --show-current)" in
  upgrade) ;;
  main) x git checkout -b upgrade ;;
  *) e "Not on main or upgrade branch" ;;
esac

for submodule in $(git submodule status | cut -d' ' -f3); do
  # The rustup script is checked in the sync.sh script.
  [ $submodule = third_party/rust-lang/rustup ] && continue
  i "Upgrade $submodule"
  ( cd $submodule
    git fetch -p origin
    head=refs/remotes/origin/HEAD
    [ $submodule = third_party/lowRISC/opentitan ] && head=refs/remotes/origin/earlgrey_1.0.0
    git checkout $head
  )
done

x sed -i 's/^\(channel = "nightly-\)[^"]*"$/\1'$(date +%F)'"/' \
  rust-toolchain.toml

get_crates() { sed -En 's/^.*ensure_cargo ([^ ]+) .*$/\1/p' scripts/wrapper.sh; }
# Updates $1 in scripts/wrapper.sh to its highest version while respecting .cargo/config.toml
# (including registry.global-min-publish-age).
update_crate() {
  local crate=$1
  local version
  rm -rf target/upgrade
  cargo new -q --vcs=none target/upgrade
  cargo add -q --manifest-path=target/upgrade/Cargo.toml --no-default-features "$crate"
  version=$(cargo pkgid -q --manifest-path=target/upgrade/Cargo.toml -p "$crate")
  rm -rf target/upgrade
  version=${version#*@}
  echo "$version" | grep -q '^[0-9]\+\.[0-9]\+\.[0-9]\+$' \
    || e "Invalid version '$version' for $crate"
  x sed -Ei 's/(ensure_cargo '"$crate"') [^ ]+ /\1 '"$version"' /' scripts/wrapper.sh
}
for crate in $(get_crates); do
  update_crate "$crate"
done

get_gems() { sed -En 's/^.*ensure_gem ([^ ]+) .*$/\1/p' scripts/wrapper.sh; }
update_gem() {
  local gem=$1
  local version
  version=$(x curl -fLSs "https://rubygems.org/api/v1/versions/$gem/latest.json" \
    | sed -En 's/^\{"version":"([^"]*)"\}$/\1/p')
  echo "$version" | grep -q '^[0-9]\+\.[0-9]\+\.[0-9]\+$' \
    || e "Invalid version '$version' for $gem"
  x sed -Ei 's/(ensure_gem '"$gem"') [^ ]+ /\1 '"$version"' /' scripts/wrapper.sh
}
for gem in $(get_gems); do
  update_gem "$gem"
done

get_repos() { sed -n 's/^    REPO=//p' scripts/wrapper.sh; }
update_repo() {
  local repo=$1
  local version
  version=$(x gh release view --repo=$repo --json=tagName --jq=.tagName)
  echo "$version" | grep -q '^v[0-9]\+\.[0-9]\+\.[0-9]\+$' \
    || e "Invalid version '$version' for $repo"
  x sed -i '\:^    REPO='$repo'$:,+1{s/VERSION=.*$/VERSION='$version'/}' scripts/wrapper.sh
}
for repo in $(get_repos); do
  update_repo $repo
done

# TODO(https://github.com/killercup/cargo-edit/issues/963): Simplify and keep only the second loop
# (without env and --recursive=false) once global-min-publish-age is supported by cargo upgrade. We
# currently only observe global-min-publish-age for indirect dependencies.
for path in $(git ls-files '*/Cargo.toml'); do
  # We first update all dependencies according to global-min-publish-age.
  x cargo update --manifest-path=$path
done
for path in $(git ls-files '*/Cargo.toml'); do
  x env CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE=allow ./scripts/wrapper.sh cargo upgrade \
    --manifest-path=$path --incompatible=allow --recursive=false
done
for path in $(git ls-files '*/Cargo.toml'); do
  # We finally make sure dependencies violating global-min-publish-age are picked up, because we
  # don't process in topological order.
  x env CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE=allow cargo metadata \
    --manifest-path=$path --format-version=1 >/dev/null
done

./scripts/audit.sh --fix

x git commit -am'Upgrade all dependencies'

d "All dependencies have been upgraded and a commit created"
