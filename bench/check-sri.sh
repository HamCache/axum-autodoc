#!/usr/bin/env bash
set -euo pipefail

source_file="${1:-axum-autodoc/src/adapters/outbound/docs_page.rs}"
fetch="${SRI_FETCH:-curl --fail --silent --show-error --location --max-time 60}"

constant() {
  tr -d '\n' < "$source_file" | grep -o "const $1: &str =[[:space:]]*\"[^\"]*\"" | head -n 1 | sed 's/.*"\([^"]*\)"$/\1/'
}

scalar_version=$(constant SCALAR_VERSION)
swagger_version=$(constant SWAGGER_VERSION)
scalar_url=$(grep -o 'https://cdn\.jsdelivr\.net/npm/@scalar/api-reference@{}/[^"]*' "$source_file" | head -n 1)
swagger_base=$(grep -o 'https://unpkg\.com/swagger-ui-dist@{}' "$source_file" | head -n 1)
swagger_css=$(grep -o '{base}/swagger-ui\.css' "$source_file" | head -n 1)
swagger_js=$(grep -o '{base}/swagger-ui-bundle\.js' "$source_file" | head -n 1)

status=0
check() {
  local name=$1 url=$2 expected actual
  expected=$(constant "$name")
  if [ -z "$url" ] || [ -z "$expected" ]; then
    echo "::error::could not read $name or its URL from $source_file"
    status=1
    return
  fi
  if ! actual=$($fetch "$url" | openssl dgst -sha384 -binary | openssl base64 -A); then
    echo "::error::could not fetch $url"
    status=1
    return
  fi
  if [ "sha384-$actual" = "$expected" ]; then
    echo "ok   $name  $url"
  else
    echo "::error::$name is $expected but $url hashes to sha384-$actual"
    status=1
  fi
}

check SCALAR_SRI "${scalar_url//\{\}/$scalar_version}"
swagger_root="${swagger_base//\{\}/$swagger_version}"
check SWAGGER_CSS_SRI "${swagger_css//\{base\}/$swagger_root}"
check SWAGGER_JS_SRI "${swagger_js//\{base\}/$swagger_root}"
exit "$status"
