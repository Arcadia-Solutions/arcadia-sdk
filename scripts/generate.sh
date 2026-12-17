#!/usr/bin/env bash
# Regenerates the clients in rust/ and typescript/ from Arcadia's OpenAPI spec. Needs java, node and
# cargo. OPENAPI_SPEC is the path or URL of the spec, a local Arcadia instance by default. Without a
# running instance, dump it from an Arcadia checkout with
# `SQLX_OFFLINE=true cargo run -q -p arcadia-api -- openapi > openapi.json`.
# VERSION is the version given to both packages, 0.0.0-main by default.
set -euo pipefail
cd "$(dirname "$0")/.."

generator_version=7.28.0
spec="${OPENAPI_SPEC:-http://127.0.0.1:8080/api/openapi.json}"
version="${VERSION:-0.0.0-main}"

jar=".cache/openapi-generator-cli-$generator_version.jar"
[ -f "$jar" ] || curl -sSfL --create-dirs -o "$jar" \
	"https://repo1.maven.org/maven2/org/openapitools/openapi-generator-cli/$generator_version/openapi-generator-cli-$generator_version.jar"
out="$(mktemp -d)"
trap 'rm -rf "$out"' EXIT
# generates into $out/$1 with the templates of $1/generator/templates, the other arguments are passed along
generate() {
	local language="$1"
	shift
	java -jar "$jar" generate -i "$spec" -o "$out/$language" -t "$language/generator/templates" \
		--global-property=apiDocs=false,modelDocs=false,apiTests=false,modelTests=false "$@" >/dev/null
}

generate rust -g rust --library reqwest \
	-p packageName=arcadia-api-client \
	-p packageVersion="$version"
rm -rf rust/src
mv "$out/rust/src" "$out/rust/Cargo.toml" rust/
node rust/generator/postprocess.mjs rust
cargo fmt --manifest-path rust/Cargo.toml

generate typescript -g typescript-fetch \
	-p importFileExtension=.js \
	-p withoutRuntimeChecks=true \
	-p modelPropertyNaming=original \
	-p paramNaming=original
rm -rf typescript/src
mv "$out/typescript" typescript/src
rm -rf typescript/src/.openapi-generator typescript/src/.openapi-generator-ignore
(cd typescript && npm version "$version" --no-git-tag-version --allow-same-version >/dev/null)
