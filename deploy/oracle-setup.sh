#!/usr/bin/env bash
# Jalankan di VPS Ubuntu 24.04 (Oracle Cloud Always Free) sebagai user ubuntu.
# Script ini hanya menyiapkan Docker + firewall; aplikasi dijalankan dari deploy/.
set -euo pipefail

if [[ ${EUID:-$(id -u)} -eq 0 ]]; then
  echo "Jalankan sebagai user ubuntu, bukan root. Script memakai sudo sendiri."
  exit 1
fi

echo "== Pasang Docker, Compose, Git, curl =="
sudo apt-get update
sudo DEBIAN_FRONTEND=noninteractive apt-get install -y \
  docker.io docker-compose-v2 git curl openssl iptables-persistent

sudo systemctl enable --now docker
sudo usermod -aG docker "$USER"

echo "== Buka port 80/443 =="
# Oracle Ubuntu image memakai iptables; aturan REJECT bisa berada di akhir rantai.
for port in 80 443; do
  if ! sudo iptables -C INPUT -p tcp --dport "$port" -j ACCEPT 2>/dev/null; then
    sudo iptables -I INPUT 1 -m state --state NEW -p tcp --dport "$port" -j ACCEPT
  fi
done
sudo netfilter-persistent save

if command -v ufw >/dev/null 2>&1 && sudo ufw status | grep -q "Status: active"; then
  sudo ufw allow 80,443/tcp
fi

echo
echo "Selesai. Logout lalu login lagi agar grup docker aktif."
echo "Setelah itu: cd ~/fintrack/deploy && cp .env.production.example .env && nano .env"
