#!/bin/bash

set -e
SERVICE="scheduled_shutdown.service"

sudo systemctl disable "$SERVICE" || true

echo "Refreshing files..."
sudo cp -a ./ /opt/scheduled_shutdown/
sudo cp "./$SERVICE" "/etc/systemd/system/$SERVICE"

echo "Reloading service..."
sudo systemctl daemon-reload
sudo systemctl enable --now "$SERVICE"
sleep 5

echo "Service status:"
sudo journalctl -u "$SERVICE" -n 10 --no-pager
systemctl status "$SERVICE"
