#!/bin/sh
set -eu

REPO="3nd3r1/jeesh"
INSTALL_DIR="${JEESH_INSTALL_DIR:-$HOME/.local/bin}"

need_cmd() {
  if ! command -v "$1" >/dev/null 2>&1; then
    echo "jeesh installer: missing required command: $1" >&2
    exit 1
  fi
}

detect_target() {
  os="$(uname -s)"
  arch="$(uname -m)"

  case "$os" in
    Linux)  os_part="unknown-linux-gnu" ;;
    Darwin) os_part="apple-darwin" ;;
    *)
      echo "jeesh installer: unsupported OS: $os" >&2
      exit 1
      ;;
  esac

  case "$arch" in
    x86_64|amd64)  arch_part="x86_64" ;;
    arm64|aarch64) arch_part="aarch64" ;;
    *)
      echo "jeesh installer: unsupported architecture: $arch" >&2
      exit 1
      ;;
  esac

  printf '%s-%s' "$arch_part" "$os_part"
}

resolve_version() {
  if [ -n "${JEESH_VERSION:-}" ]; then
    printf '%s' "$JEESH_VERSION"
    return
  fi

  tag="$(curl -fsSL "https://api.github.com/repos/${REPO}/releases/latest" \
    | sed -n 's/.*"tag_name":[[:space:]]*"\([^"]*\)".*/\1/p' \
    | head -n 1)"

  if [ -z "$tag" ]; then
    echo "jeesh installer: failed to resolve latest release tag from GitHub" >&2
    echo "hint: install from source with: cargo install --git https://github.com/${REPO}" >&2
    exit 1
  fi

  printf '%s' "$tag"
}

verify_checksum() {
  archive_path="$1"
  checksums_path="$2"
  archive_name="$(basename "$archive_path")"

  expected="$(awk -v name="$archive_name" '$2 == name { print $1; exit }' "$checksums_path")"
  if [ -z "$expected" ]; then
    echo "jeesh installer: checksum not found for $archive_name" >&2
    exit 1
  fi

  if command -v sha256sum >/dev/null 2>&1; then
    actual="$(sha256sum "$archive_path" | awk '{ print $1 }')"
  elif command -v shasum >/dev/null 2>&1; then
    actual="$(shasum -a 256 "$archive_path" | awk '{ print $1 }')"
  else
    echo "jeesh installer: neither sha256sum nor shasum found; cannot verify download" >&2
    exit 1
  fi

  if [ "$expected" != "$actual" ]; then
    echo "jeesh installer: checksum mismatch for $archive_name" >&2
    exit 1
  fi
}

main() {
  need_cmd curl
  need_cmd tar

  target="$(detect_target)"
  version="$(resolve_version)"
  archive="jeesh-${version}-${target}.tar.gz"
  base_url="https://github.com/${REPO}/releases/download/${version}"

  tmpdir="$(mktemp -d)"
  trap 'rm -rf "$tmpdir"' EXIT INT TERM

  echo "Downloading jeesh ${version} (${target})..."
  curl -fsSL "${base_url}/${archive}" -o "${tmpdir}/${archive}"
  curl -fsSL "${base_url}/checksums.txt" -o "${tmpdir}/checksums.txt"

  verify_checksum "${tmpdir}/${archive}" "${tmpdir}/checksums.txt"

  mkdir -p "$INSTALL_DIR"
  tar -xzf "${tmpdir}/${archive}" -C "$tmpdir"
  install -m 755 "${tmpdir}/jeesh" "${INSTALL_DIR}/jeesh"

  echo "Installed jeesh ${version} to ${INSTALL_DIR}/jeesh"
  case ":${PATH}:" in
    *":${INSTALL_DIR}:"*) ;;
    *)
      echo "Add ${INSTALL_DIR} to your PATH to run 'jeesh' directly."
      ;;
  esac
}

main "$@"
