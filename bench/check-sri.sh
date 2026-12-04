#!/usr/bin/env bash
set -euo pipefail

mode=hash
if [ "${1:-}" = "--cors" ]; then
  mode=cors
  shift
fi
source_file="${1:-axum-autodoc/src/adapters/outbound/docs_page.rs}"
fetch="${SRI_FETCH:-curl --fail --silent --show-error --location --max-time 60}"
origin="${SRI_ORIGIN:-https://example.com}"
cdn_base="${SRI_CDN_BASE:-}"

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
mapped() {
  if [ -n "$cdn_base" ]; then
    printf '%s\n' "$1" | sed "s|^https://[^/]*|$cdn_base|"
  else
    printf '%s\n' "$1"
  fi
}

check_cors() {
  local name=$1 url=$2 allow
  if [ -z "$url" ]; then
    echo "::error::could not read the URL of $name from $source_file"
    status=1
    return
  fi
  url=$(mapped "$url")
  if ! allow=$($fetch --header "Origin: $origin" --output /dev/null --write-out '%header{access-control-allow-origin}' "$url"); then
    echo "::error::could not fetch $url"
    status=1
    return
  fi
  if [ "$allow" = "*" ] || [ "$allow" = "$origin" ]; then
    echo "ok   $name  $url  access-control-allow-origin: $allow"
  else
    echo "::error::$name at $url answers a request with Origin $origin with access-control-allow-origin: '${allow:-<missing>}', so the browser blocks its integrity check"
    status=1
  fi
}

check() {
  local name=$1 url=$2 expected actual
  expected=$(constant "$name")
  if [ -z "$url" ] || [ -z "$expected" ]; then
    echo "::error::could not read $name or its URL from $source_file"
    status=1
    return
  fi
  url=$(mapped "$url")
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

swagger_root="${swagger_base//\{\}/$swagger_version}"
if [ "$mode" = cors ]; then
  verify=check_cors
else
  verify=check
fi
$verify SCALAR_SRI "${scalar_url//\{\}/$scalar_version}"
$verify SWAGGER_CSS_SRI "${swagger_css//\{base\}/$swagger_root}"
$verify SWAGGER_JS_SRI "${swagger_js//\{base\}/$swagger_root}"
exit "$status"
