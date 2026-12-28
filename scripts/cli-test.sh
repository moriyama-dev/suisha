#!/bin/sh
# Checks the installed `suisha` command from end to end, including a real
# install and removal through the root helper.
# Usage: scripts/cli-test.sh EXPECTED_VERSION
# Meant for a throwaway machine where sudo asks for no password (a CI
# runner): it installs and removes the small apt package "sl".
set -eu

VERSION="$1"

test "$(command -v suisha)" = /usr/bin/suisha
# The command must not need anything a window needs.
if ldd /usr/bin/suisha | grep -E 'webkit|gtk'; then
    echo "The suisha command links against desktop libraries." >&2
    exit 1
fi

suisha version | grep -Fx "suisha $VERSION"
suisha --version | grep -Fx "suisha $VERSION"
suisha help > /dev/null
SUISHA_LANG=ja suisha help | grep -q '使い方'

suisha status
suisha status --json | jq -e --arg v "$VERSION" '.version == $v'
suisha updates
suisha schedule
suisha update --dry-run
suisha update --dry-run --json | jq -e '.dryRun and (.commands | length > 0)'
suisha export | jq -e '.format == "suisha-setup" and (.packages | length > 0)'
suisha report --json | jq -e '.url | startswith("https://github.com/moriyama-dev/suisha/issues/new?")'

# Without a terminal and without --yes, nothing is changed.
if suisha install apt:sl < /dev/null; then
    echo "suisha changed the system without being told to." >&2
    exit 1
fi

suisha install apt:sl --yes
dpkg-query -W -f '${db:Status-Abbrev}\n' sl | grep -q '^ii'
suisha list --manager apt | grep -q '^apt:sl '
suisha remove sl --yes
if dpkg-query -W -f '${db:Status-Abbrev}\n' sl 2> /dev/null | grep -q '^ii'; then
    echo "sl is still installed." >&2
    exit 1
fi
suisha history --json | jq -e '.[0].action == "remove" and .[0].success and .[1].action == "install" and .[1].success'

# The base system is not in the list, so it cannot be removed by accident.
if suisha remove apt:bash --yes; then
    echo "suisha agreed to remove bash." >&2
    exit 1
fi
if suisha frobnicate 2> /dev/null; then
    echo "suisha accepted an unknown command." >&2
    exit 1
fi
# Firmware needs fwupd. Without it, as on GitHub's runners, the command says so.
if command -v fwupdmgr > /dev/null; then
    suisha firmware
elif message="$(suisha firmware 2>&1)" || ! echo "${message}" | grep -F fwupd; then
    echo "suisha firmware did not say that fwupd is missing." >&2
    exit 1
fi
# An apt source that is turned off, as an upgrade of Ubuntu leaves it, is
# found, turned on again, and brings its update.
suisha sources > /dev/null
work="$(mktemp -d)"
chmod 755 "${work}"
for version in 1.0 2.0; do
    mkdir -p "${work}/pkg/DEBIAN" "${work}/repo"
    printf 'Package: suisha-test-app\nVersion: %s\nArchitecture: all\nMaintainer: Test <test@example.com>\nDescription: Test\n' \
        "${version}" > "${work}/pkg/DEBIAN/control"
    dpkg-deb --build "${work}/pkg" "${work}/repo/app_${version}.deb" > /dev/null
done
sudo dpkg -i "${work}/repo/app_1.0.deb" > /dev/null
rm "${work}/repo/app_1.0.deb"
{
    dpkg-deb --field "${work}/repo/app_2.0.deb"
    echo "Filename: ./app_2.0.deb"
    echo "Size: $(stat -c %s "${work}/repo/app_2.0.deb")"
    echo "SHA256: $(sha256sum "${work}/repo/app_2.0.deb" | cut -d ' ' -f 1)"
} > "${work}/repo/Packages"
printf 'Enabled: no\nTypes: deb\nURIs: http://127.0.0.1:8461/\nSuites: ./\nTrusted: yes\n' \
    | sudo tee /etc/apt/sources.list.d/suisha-test.sources > /dev/null
python3 -m http.server 8461 --bind 127.0.0.1 --directory "${work}/repo" > /dev/null 2>&1 &
server=$!
trap 'kill "${server}"' EXIT
sleep 2
suisha sources --json \
    | jq -e '.sources[] | select(.id == "suisha-test.sources:1") | .state == "updates"'
suisha sources enable suisha-test --yes
suisha updates | grep '^apt:suisha-test-app '
suisha update apt:suisha-test-app --yes
dpkg-query -W -f '${Version}\n' suisha-test-app | grep -Fx 2.0
sudo dpkg -r suisha-test-app > /dev/null
sudo rm -r /etc/apt/sources.list.d/suisha-test.sources "${work}"

echo "The suisha command works."
