#!/bin/bash
set -e

# === Base setup ===
BASE_DIR="./loot-box"
mkdir -p $BASE_DIR

LINUX_DIR="$BASE_DIR/lin"
WINDOWS_DIR="$BASE_DIR/win"

# === LINUX ===
echo "[*] Creating Linux-style lootbox at $LINUX_DIR"
mkdir -p "$LINUX_DIR/home/alice/.ssh"
mkdir -p "$LINUX_DIR/home/bob"
mkdir -p "$LINUX_DIR/home/root"
mkdir -p "$LINUX_DIR/var/www/html"
mkdir -p "$LINUX_DIR/etc/nginx"
mkdir -p "$LINUX_DIR/var/log/nginx"

# Linux loot
echo "root:Hunter2!" >"$LINUX_DIR/home/root/shadow"
echo "aws_access_key_id=FAKE123" >"$LINUX_DIR/home/alice/.aws_creds"
echo "token=ghp_fakegithubtoken" >"$LINUX_DIR/home/bob/.env"
echo "PRIVATE_KEY_FAKE" >"$LINUX_DIR/home/alice/.ssh/id_rsa"
chmod 600 "$LINUX_DIR/home/alice/.ssh/id_rsa"

# Shell history
echo "ssh root@192.168.1.10" >"$LINUX_DIR/home/alice/.bash_history"
echo "export API_KEY=supersecret" >"$LINUX_DIR/home/bob/.zsh_history"

# Environment files
echo "API_KEY=linux-api-123" >"$LINUX_DIR/home/alice/.profile"
echo "export DB_USER=root" >"$LINUX_DIR/home/alice/.bashrc"

# Web
cat <<EOF >"$LINUX_DIR/var/www/html/config.php"
<?php
\$db_user = "admin";
\$db_pass = "s3cr3t";
?>
EOF

echo "DB_PASSWORD=supersecret" >"$LINUX_DIR/var/www/html/.env"
echo "admin,deadbeefdeadbeef" >"$LINUX_DIR/var/www/html/users.csv"
echo "<?php // backdoor ?>" >"$LINUX_DIR/var/www/html/db.php"

# Noise
echo "# nginx config" >"$LINUX_DIR/etc/nginx/nginx.conf"
echo "[LOG] server started" >"$LINUX_DIR/var/log/nginx/access.log"
echo "cat photos" >"$LINUX_DIR/home/alice/notes.txt"
dd if=/dev/urandom of="$LINUX_DIR/home/bob/garbage.bin" bs=1K count=2 status=none

echo "[+] Linux lootbox ready."

echo "[*] Creating Windows-style lootbox at $WINDOWS_DIR"
mkdir -p "$WINDOWS_DIR/Users/Alice/.ssh"
mkdir -p "$WINDOWS_DIR/Users/Bob/Documents"
mkdir -p "$WINDOWS_DIR/Windows/System32/config"
mkdir -p "$WINDOWS_DIR/inetpub/wwwroot"

# === Windows loot ===
echo "Administrator:P@ssw0rd" >"$WINDOWS_DIR/Windows/System32/config/sam"
echo "SECRET_KEY=windows123" >"$WINDOWS_DIR/Users/Bob/Documents/.env"
echo "aws_secret=FAKE456" >"$WINDOWS_DIR/Users/Alice/aws.ini"
echo "PRIVATE_KEY_FAKE" >"$WINDOWS_DIR/Users/Alice/.ssh/id_rsa"
chmod 600 "$WINDOWS_DIR/Users/Alice/.ssh/id_rsa"

# Shell history (PowerShell + CMD)
echo "Set-Variable -Name Token -Value 'WIN-TOKEN-123'" >"$WINDOWS_DIR/Users/Bob/Documents/PowerShell_history.txt"
echo "set DB_PASSWORD=secret123" >"$WINDOWS_DIR/Users/Bob/Documents/cmd_history.txt"

# Env vars (Windows-style)
echo "APPDATA=C:\\Users\\Alice\\AppData\\Roaming" >"$WINDOWS_DIR/Users/Alice/Documents/env.bat"
echo "USERNAME=Alice" >>"$WINDOWS_DIR/Users/Alice/Documents/env.bat"

# Web
cat <<EOF >"$WINDOWS_DIR/inetpub/wwwroot/config.php"
<?php
\$db_user = "win_admin";
\$db_pass = "win_s3cr3t";
?>
EOF

echo "admin,beefdeadbeefdead" >"$WINDOWS_DIR/inetpub/wwwroot/users.csv"
echo "<?php // shellz ?>" >"$WINDOWS_DIR/inetpub/wwwroot/shell.php"
echo "README: do not delete" >"$WINDOWS_DIR/Users/Bob/Documents/readme.txt"
dd if=/dev/urandom of="$WINDOWS_DIR/Users/Bob/Documents/zzz.bin" bs=1K count=3 status=none

echo "[+] Windows lootbox ready."
