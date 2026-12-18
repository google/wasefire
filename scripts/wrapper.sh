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

# This script runs the provided command possibly installing it if needed.

ROOT="$(dirname "$0")"
# We don't support running from the scripts directory itself.
[ "${ROOT%scripts}" != "$ROOT" ]
ROOT="${ROOT%/scripts}"

. "$ROOT/scripts/log.sh"
. "$ROOT/scripts/system.sh"

CARGO_ROOT="$ROOT/.root"
export PATH="$CARGO_ROOT/bin:$PATH"
mkdir -p "$CARGO_ROOT/bin" "$CARGO_ROOT/tag"

run() {
  [ "$WASEFIRE_WRAPPER_EXEC" = n ] && exit 0
  exec "$@"
}

ensure_cargo() {
  local flags="$1@$2"
  { cargo install --list --root="$CARGO_ROOT" | grep -q "^$1 v$2:\$"; } && return
  shift 2
  x cargo install --locked --root="$CARGO_ROOT" "$flags" "$@"
}

IS_CARGO=y
# This list is read and modified by scripts/upgrade.sh. It is also read by scripts/ci-cache.sh.
case "$1" in
  cargo)
    case "$2" in
      audit) ensure_cargo cargo-audit 0.23.0 --features=fix ;;
      bloat) ensure_cargo cargo-bloat 0.12.1 ;;
      semver-checks) ensure_cargo cargo-semver-checks 0.51.0 ;;
      upgrade) ensure_cargo cargo-edit 0.13.14 ;;
      *) e "Wrapper does not support 'cargo $2'" ;;
    esac
    ;;
  defmt-print) ensure_cargo defmt-print 1.2.0 ;;
  mdbook) ensure_cargo mdbook 0.5.4 ;;
  nrfdfu) ensure_cargo nrfdfu 0.2.1 ;;
  probe-rs) ensure_cargo probe-rs-tools 0.32.0 ;;
  rust-objcopy|rust-size) ensure_cargo cargo-binutils 0.4.0 ;;
  trunk) ensure_cargo trunk 0.22.2 ;;
  twiggy) ensure_cargo twiggy 0.8.0 ;;
  *) IS_CARGO=n ;;
esac
[ $IS_CARGO = y ] && run "$@"

ensure_gem() {
  ensure bin gem
  export GEM_HOME="$CARGO_ROOT/gem/$1"
  export GEM_PATH="$GEM_HOME"
  { gem list --local --exact "$1" | grep -q "^$1 ($2)\$"; } && return
  rm -rf "$GEM_HOME"
  x gem install --no-document --install-dir="$GEM_HOME" "$1" --version="$2" >&2
}

IS_GEM=y
# This list is read and modified by scripts/upgrade.sh. It is also read by scripts/ci-cache.sh.
case "$1" in
  mdl) ensure_gem mdl 0.18.1 ;;
  *) IS_GEM=n ;;
esac
if [ $IS_GEM = y ]; then
  cmd="$1"; shift
  run ruby "$GEM_HOME/bin/$cmd" "$@"
fi

# download <URL> [<chmod> [<name>]]
download() {
  local name="${3:-${1##*/}}"
  x curl -fLSso "$CARGO_ROOT/bin/$name" "$1"
  [ -z "$2" ] || x chmod "$2" "$CARGO_ROOT/bin/$name"
}
github_url() {
  URL=https://github.com/$REPO/releases/download/$VERSION/$1
}
tag_installed() {
  local file=$CARGO_ROOT/tag/$1
  [ -e $file ] && [ "$(cat $file)" = $VERSION ]
}
install_tag() {
  echo $VERSION > $CARGO_ROOT/tag/$1
}

IS_LOCAL=y
case "$1" in
  bazel)
    REPO=bazelbuild/bazelisk
    VERSION=v1.31.0
    if ! tag_installed bazel; then
      github_url bazelisk-linux-amd64
      download $URL +x bazel
      install_tag bazel
    fi ;;
  tombi)
    REPO=tombi-toml/tombi
    VERSION=v1.11.3
    if ! tag_installed tombi; then
      ASSET=tombi-cli-${VERSION#v}-x86_64-unknown-linux-musl
      github_url $ASSET.tar.gz
      x curl -fLSs $URL | x tar xzO $ASSET/tombi > "$CARGO_ROOT/bin/tombi"
      x chmod +x "$CARGO_ROOT/bin/tombi"
      install_tag tombi
    fi ;;
  uf2conv.py)
    if ! has bin "$1"; then
      URL=https://raw.githubusercontent.com/microsoft/uf2/refs/heads/master/utils
      download $URL/uf2conv.py +x
      download $URL/uf2families.json
    fi ;;
  *) IS_LOCAL=n ;;
esac
[ $IS_LOCAL = y ] && run "$@"

ensure bin "$1"
run "$@"
