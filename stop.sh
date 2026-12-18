set -eu
p=/run/personal-manager/pid
if [ -f "$p" ]; then
  read -r pid < "$p"
  case "$pid" in ''|*[!0-9]*) exit 1;; esac
  if [ "$(cat /proc/"$pid"/comm 2>/dev/null || true)" = openvpn ]; then kill -TERM "$pid"; fi
fi
