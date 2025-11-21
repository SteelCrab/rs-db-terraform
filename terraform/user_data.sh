#!/bin/bash
set -e

# Update system
dnf update -y

# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source ~/.cargo/env

# Install git and development tools
dnf install -y git gcc openssl-devel pkg-config

# Create app directory
mkdir -p /opt/rds-crud-app
cd /opt/rds-crud-app

# Create .env file
cat > /opt/rds-crud-app/.env << EOF
DATABASE_URL=postgres://${db_username}:${db_password}@${db_host}:${db_port}/${db_name}
EOF

echo "EC2 instance setup complete!"
echo "Database URL: postgres://${db_username}:****@${db_host}:${db_port}/${db_name}"
