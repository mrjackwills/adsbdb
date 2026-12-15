#!/bin/sh

main() {
	pg_isready -U "$DB_NAME" -p "${DOCKER_PG_PORT}" >/dev/null 2>&1
}

main
