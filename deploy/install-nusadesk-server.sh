#!/usr/bin/env bash
# Install the NusaDesk ID/relay server (official rustdesk-server: hbbs + hbbr) on a
# Debian/Ubuntu VPS, as systemd services. Run as root:
#
#   curl -fsSL https://raw.githubusercontent.com/pakteguhcom/nusadesk/main/deploy/install-nusadesk-server.sh | sudo bash
#
# Safe to run again: it upgrades the binaries and keeps the existing key pair.
set -euo pipefail

VERSION="${RUSTDESK_SERVER_VERSION:-1.1.16}"
DATA_DIR=/var/lib/nusadesk-server
BIN_DIR=/opt/nusadesk-server

[ "$(id -u)" -eq 0 ] || { echo "Jalankan sebagai root (pakai sudo)." >&2; exit 1; }

case "$(uname -m)" in
  x86_64 | amd64) ARCH=amd64 ;;
  aarch64 | arm64) ARCH=arm64v8 ;;
  armv7l) ARCH=armv7 ;;
  *) echo "Arsitektur $(uname -m) tidak didukung." >&2; exit 1 ;;
esac

export DEBIAN_FRONTEND=noninteractive
apt-get update -y >/dev/null
apt-get install -y curl unzip >/dev/null

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
curl -fsSL -o "$tmp/server.zip" \
  "https://github.com/rustdesk/rustdesk-server/releases/download/${VERSION}/rustdesk-server-linux-${ARCH}.zip"
unzip -q "$tmp/server.zip" -d "$tmp/x"

mkdir -p "$BIN_DIR" "$DATA_DIR"
systemctl stop nusadesk-hbbs nusadesk-hbbr 2>/dev/null || true
install -m 0755 "$(find "$tmp/x" -type f -name hbbs | head -n1)" "$BIN_DIR/hbbs"
install -m 0755 "$(find "$tmp/x" -type f -name hbbr | head -n1)" "$BIN_DIR/hbbr"

# -k _ : only clients that hold this server's public key may connect.
cat >/etc/systemd/system/nusadesk-hbbs.service <<EOF
[Unit]
Description=NusaDesk ID/rendezvous server (hbbs)
After=network-online.target
Wants=network-online.target

[Service]
WorkingDirectory=$DATA_DIR
ExecStart=$BIN_DIR/hbbs -k _
Restart=always
RestartSec=3
LimitNOFILE=1000000

[Install]
WantedBy=multi-user.target
EOF

cat >/etc/systemd/system/nusadesk-hbbr.service <<EOF
[Unit]
Description=NusaDesk relay server (hbbr)
After=network-online.target
Wants=network-online.target

[Service]
WorkingDirectory=$DATA_DIR
ExecStart=$BIN_DIR/hbbr -k _
Restart=always
RestartSec=3
LimitNOFILE=1000000

[Install]
WantedBy=multi-user.target
EOF

systemctl daemon-reload
systemctl enable --now nusadesk-hbbs nusadesk-hbbr

if command -v ufw >/dev/null && ufw status | grep -q "Status: active"; then
  ufw allow 21115:21119/tcp >/dev/null
  ufw allow 21116/udp >/dev/null
fi

for _ in $(seq 1 20); do
  [ -s "$DATA_DIR/id_ed25519.pub" ] && break
  sleep 1
done

IP=$(curl -fsS4 https://api.ipify.org 2>/dev/null || hostname -I | awk '{print $1}')
echo
echo "=============================================="
echo " NusaDesk server berjalan"
echo "=============================================="
systemctl --no-pager --lines=0 status nusadesk-hbbs nusadesk-hbbr | grep -E "nusadesk-|Active:"
echo
echo "Alamat server (ID & relay): $IP"
echo "Public key               : $(cat "$DATA_DIR/id_ed25519.pub")"
echo
echo "Kirim alamat dan public key di atas untuk ditanam di aplikasi."
echo "JANGAN bagikan $DATA_DIR/id_ed25519 (private key)."
echo
echo "Port yang harus terbuka di firewall penyedia VPS:"
echo "  TCP 21115-21119, UDP 21116"
