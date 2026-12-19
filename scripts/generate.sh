#!/usr/bin/env bash
# Regenerates the clients in rust/, typescript/, go/ and dotnet/ from Arcadia's OpenAPI spec. Needs java,
# node, cargo and go. OPENAPI_SPEC is the path or URL of the spec, a local Arcadia instance by default. Without a
# running instance, dump it from an Arcadia checkout with
# `SQLX_OFFLINE=true cargo run -q -p arcadia-api -- openapi > openapi.json`.
# VERSION is the version given to the Rust and TypeScript packages, 0.0.0-main by default.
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
# generates $2 into $out/$1 with the templates of $1/generator/templates, the other arguments are passed along
generate() {
	local language="$1" input="$2"
	shift 2
	java -jar "$jar" generate -i "$input" -o "$out/$language" -t "$language/generator/templates" \
		--global-property=apiDocs=false,modelDocs=false,apiTests=false,modelTests=false "$@" >/dev/null
}

generate rust "$spec" -g rust --library reqwest \
	-p packageName=arcadia-api-client \
	-p packageVersion="$version"
rm -rf rust/src
mv "$out/rust/src" "$out/rust/Cargo.toml" rust/
node rust/generator/postprocess.mjs rust
cargo fmt --manifest-path rust/Cargo.toml

generate typescript "$spec" -g typescript-fetch \
	-p importFileExtension=.js \
	-p withoutRuntimeChecks=true \
	-p modelPropertyNaming=original \
	-p paramNaming=original
rm -rf typescript/src
mv "$out/typescript" typescript/src
rm -rf typescript/src/.openapi-generator typescript/src/.openapi-generator-ignore
(cd typescript && npm version "$version" --no-git-tag-version --allow-same-version >/dev/null)

# Go and C# have no tagged unions
merged="$out/openapi.json"
node scripts/merge-one-of.mjs "$spec" >"$merged"

generate go "$merged" -g go \
	-p packageName=arcadia \
	-p withGoMod=false \
	--type-mappings=AnyType=any \
	--global-property=models,apis,supportingFiles=client.go
rm -f go/*.go
mv "$out"/go/*.go go/
go run golang.org/x/tools/cmd/goimports@v0.54.0 -w go

generate dotnet "$merged" -g csharp -c dotnet/generator/config.yaml \
	-p packageName=Arcadia.ApiClient \
	-p useDateTimeOffset=true \
	--global-property=models,apis,supportingFiles=ArcadiaClient.cs
rm -rf dotnet/src
mkdir dotnet/src
mv "$out/dotnet/src/Arcadia.ApiClient/Api" "$out/dotnet/src/Arcadia.ApiClient/Model" "$out/dotnet/ArcadiaClient.cs" dotnet/src/
