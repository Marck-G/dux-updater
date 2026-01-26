#!/bin/bash

# install duckdns
echo "Installing duckdns-updater..."
sudo mkdir -p /usr/local/bin
sudo cp ./release/duckdns-updater /usr/local/bin/duckdns-updater
echo "Installing config.toml..."
sudo cp ./config.toml /etc/duckdns/config.toml
echo "Installing logs..."
sudo mkdir -p /var/log/duckdns
sudo chown -R duckdns:duckdns /var/log/duckdns
sudo chown -R duckdns:duckdns /etc/duckdns
sudo chown duckdns:duckdns /usr/local/bin/duckdns-updater
sudo chown duckdns:duckdns /etc/duckdns/config.toml
echo "Installing service..."
#install service
sudo cp ./assets/duckdns.service /etc/systemd/system/duckdns.service
sudo systemctl daemon-reload
sudo systemctl enable duckdns
sudo systemctl start duckdns
echo "Done!"

