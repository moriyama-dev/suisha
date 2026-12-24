#!/bin/bash
# Sign Suisha for macOS with the same certificate in every release.
#
# macOS remembers what it allowed an app to do (App Management, for one) by the
# app's signature. An ad-hoc signature is different in every build, so each
# update looked like a new app and the permission was gone. Signed with one
# certificate, every version is the same app to macOS and the permission stays.
#
# The certificate is self-signed. It says that two builds come from the same
# place, not who that is, and it does not replace Apple's notarization.
#
#   macos-signing.sh prepare        put the certificate in a keychain of its own
#   macos-signing.sh check <app>    make sure <app> carries that signature
#
# In a release, MACOS_SIGNING_KEY holds the private key that belongs to
# packaging/macos/signing-cert.pem. Without it, `prepare` makes a certificate
# that lives only for this run, so test builds take the same steps and need no
# secret. MACOS_SIGNING_REQUIRE_KEY=1 makes a missing key an error instead.
set -euo pipefail

# The system's own openssl: its PKCS#12 files are the kind `security` reads
openssl=/usr/bin/openssl
bundle_id=dev.moriyama.suisha
here="$(cd "$(dirname "$0")/.." && pwd)"
work="${RUNNER_TEMP:-${TMPDIR:-/tmp}}/suisha-signing"

fingerprint() {
  "${openssl}" x509 -in "$1" -noout -fingerprint -sha1 | sed 's/.*=//; s/://g'
}

prepare() {
  rm -rf "${work}"
  mkdir -p "${work}"
  chmod 700 "${work}"
  local key="${work}/key.pem" cert="${work}/cert.pem"

  if [ -n "${MACOS_SIGNING_KEY:-}" ]; then
    (umask 077 && printf '%s\n' "${MACOS_SIGNING_KEY}" > "${key}")
    cp "${here}/packaging/macos/signing-cert.pem" "${cert}"
    if [ "$("${openssl}" x509 -in "${cert}" -noout -pubkey | shasum -a 256)" != \
         "$("${openssl}" pkey -in "${key}" -pubout | shasum -a 256)" ]; then
      echo "MACOS_SIGNING_KEY does not belong to packaging/macos/signing-cert.pem" >&2
      exit 1
    fi
    echo "Signing with the release certificate"
  elif [ "${MACOS_SIGNING_REQUIRE_KEY:-}" = 1 ]; then
    echo "MACOS_SIGNING_KEY is not set: a release must be signed with the release certificate" >&2
    exit 1
  else
    cat > "${work}/cert.cnf" <<'CNF'
[req]
distinguished_name = dn
x509_extensions = ext
prompt = no
[dn]
CN = Suisha test build
[ext]
basicConstraints = critical,CA:false
keyUsage = critical,digitalSignature
extendedKeyUsage = critical,codeSigning
CNF
    (umask 077 && "${openssl}" req -x509 -newkey rsa:2048 -nodes -days 2 \
      -config "${work}/cert.cnf" -keyout "${key}" -out "${cert}" 2> /dev/null)
    echo "Signing with a certificate made for this run only"
  fi

  local keychain="${work}/signing.keychain-db" password
  password="$("${openssl}" rand -hex 24)"
  "${openssl}" pkcs12 -export -inkey "${key}" -in "${cert}" -name "Suisha" \
    -out "${work}/cert.p12" -passout "pass:${password}"
  security create-keychain -p "${password}" "${keychain}"
  security set-keychain-settings -lut 21600 "${keychain}"
  security unlock-keychain -p "${password}" "${keychain}"
  security import "${work}/cert.p12" -k "${keychain}" -P "${password}" -T /usr/bin/codesign > /dev/null
  security set-key-partition-list -S apple-tool:,apple: -s -k "${password}" "${keychain}" > /dev/null
  rm -f "${key}" "${work}/cert.p12"

  # codesign looks through the keychains on the search list
  local listed=()
  while IFS= read -r line; do
    line="${line#"${line%%[![:space:]]*}"}"
    line="${line#\"}"
    listed+=("${line%\"}")
  done < <(security list-keychains -d user)
  security list-keychains -d user -s "${keychain}" ${listed[@]+"${listed[@]}"}

  local identity
  identity="$(fingerprint "${cert}")"
  echo "Certificate: ${identity}"
  # Tauri signs the app and the disk image with this identity
  if [ -n "${GITHUB_ENV:-}" ]; then
    echo "APPLE_SIGNING_IDENTITY=${identity}" >> "${GITHUB_ENV}"
  fi
}

check() {
  local app="$1" cert="${work}/cert.pem" identity requirement
  identity="$(fingerprint "${cert}" | tr 'A-F' 'a-f')"
  requirement="identifier \"${bundle_id}\" and certificate leaf = H\"${identity}\""
  # An invalid signature only shows up as a crash at launch, so check it here
  codesign --verify --deep --strict --verbose=2 "${app}"
  # What macOS will hold later versions against: it must name the certificate,
  # not this one build
  codesign --display --requirements - "${app}" 2>&1 | grep designated
  codesign --verify -R="${requirement}" "${app}"
  echo "${app}: signed with ${identity}"
}

case "${1:-}" in
  prepare) prepare ;;
  check)
    [ $# -eq 2 ] || { echo "usage: $0 check <app>" >&2; exit 2; }
    check "$2"
    ;;
  *)
    echo "usage: $0 prepare | check <app>" >&2
    exit 2
    ;;
esac
