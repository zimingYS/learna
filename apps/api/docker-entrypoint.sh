#!/bin/sh
set -eu

# Apply database migrations before the API starts accepting requests.
migrate
exec learna-api
