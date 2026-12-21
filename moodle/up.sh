#!/usr/bin/env bash
# Levanta un Moodle 5.1 local vacío en MOODLE_DIR (por defecto ~/moodle-local). Descarga ~2 GB la primera vez.
set -euo pipefail
AQUI="$(cd "$(dirname "$0")" && pwd)"
MOODLE_DIR="${MOODLE_DIR:-$HOME/moodle-local}"
mkdir -p "$MOODLE_DIR"; cd "$MOODLE_DIR"
cp -n "$AQUI/docker-compose.yml" .
if [ ! -f .env ]; then
  umask 077
  printf 'DBPASS=%s\nADMIN_USER=admin\nADMIN_PASS=Aa1!%s\n' \
    "$(head -c 18 /dev/urandom | base64 | tr -dc A-Za-z0-9 | head -c 20)" \
    "$(head -c 18 /dev/urandom | base64 | tr -dc A-Za-z0-9 | head -c 14)" > .env
fi
[ -d moodle ] || git clone --depth 1 --branch MOODLE_501_STABLE https://github.com/moodle/moodle.git moodle
docker compose up -d
docker compose exec -T web composer install --no-dev --no-interaction --prefer-dist -d /var/www/html
docker compose exec -T web chown www-data:www-data /var/www/moodledata /var/www/html
if [ ! -f moodle/config.php ]; then
  set -a; . ./.env; set +a
  docker compose exec -T -u www-data web php admin/cli/install.php --lang=es --wwwroot=http://localhost:8080 \
    --dataroot=/var/www/moodledata --dbtype=mariadb --dbhost=db --dbname=moodle --dbuser=moodle --dbpass="$DBPASS" \
    --fullname="Moodle de pruebas local" --shortname=LOCAL --adminuser=admin --adminpass="$ADMIN_PASS" \
    --adminemail=admin@example.invalid --agree-license --non-interactive
fi
echo "Listo: http://localhost:8080 (usuario y contraseña de administrador en $MOODLE_DIR/.env)"
