set -eu
umask 077
mkdir -p /run/personal-manager
chmod 700 /run/personal-manager
exec 9>/run/personal-manager/lock
flock -n 9 || { echo 'Managed VPN already running'; exit 1; }
IFS= read -r username
IFS= read -r password
rm -f /run/personal-manager/auth
if ! cred=$(mktemp /run/personal-manager/auth.XXXXXX); then
  echo 'Failed to create temporary VPN credentials file under /run/personal-manager' >&2
  exit 1
fi
if [ -z "$cred" ] || [ ! -f "$cred" ]; then
  echo 'mktemp did not return a usable VPN credentials file' >&2
  exit 1
fi
child=''
cleanup() { service tinyproxy stop >/dev/null 2>&1 || true; if [ -n "$child" ]; then kill "$child" 2>/dev/null || true; wait "$child" 2>/dev/null || true; fi; rm -f "$cred" /run/personal-manager/pid; }
trap cleanup EXIT
trap 'exit 0' TERM INT HUP
printf '%s\n%s\n' "$username" "$password" > "$cred"
unset username password
# Proxy is started before tunnel readiness; not a kill switch.
service tinyproxy restart
openvpn --config "$1" --auth-user-pass "$cred" --auth-nocache --auth-retry none --verb 3 &
child=$!
printf '%s\n' "$child" > /run/personal-manager/pid
wait "$child"
