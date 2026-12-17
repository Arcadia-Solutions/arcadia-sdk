// Post-processes the generated crate given as argument:
// - gates each API module behind a Cargo feature named after it (`title_group_api` -> `title-group`),
//   and each model behind the features of the APIs using it, directly or through other models.
//   Models no API uses are only compiled with `full`, which turns on every API and is the default
// - drops the `rename` of the fields whose name already is the serialized one
// - fixes the enums of multipart form parameters, which the generator prefixes with `models::` twice
// - imports `crate::models` in the API and model files using it
import fs from "node:fs";

const dir = process.argv[2];
const read = (path) => fs.readFileSync(`${dir}/${path}`, "utf8");
const write = (path, content) => fs.writeFileSync(`${dir}/${path}`, content);
const withModelsImport = (src) => (src.includes("models::") ? `use crate::models;\n${src}` : src);
const cfg = (features) =>
	features.length === 1
		? `#[cfg(feature = "${features[0]}")]`
		: `#[cfg(any(${features.toSorted().map((f) => `feature = "${f}"`).join(", ")}))]`;

const apisMod = read("src/apis/mod.rs");
const apis = [...apisMod.matchAll(/^pub mod (\w+)_api;$/gm)].map((m) => m[1]);
const featureOf = (api) => api.replaceAll("_", "-");
for (const api of apis) {
	const path = `src/apis/${api}_api.rs`;
	write(path, withModelsImport(read(path).replaceAll("models::models::", "models::")));
}

const modelsMod = read("src/models/mod.rs");
const moduleOfType = new Map([...modelsMod.matchAll(/^pub use self::(\w+)::(\w+);$/gm)].map((m) => [m[2], m[1]]));
const referencedModules = (src) =>
	[...src.matchAll(/models::(\w+)/g)].map((m) => moduleOfType.get(m[1])).filter(Boolean);

const featuresOfModule = new Map();
for (const api of apis) {
	const feature = featureOf(api);
	const queue = referencedModules(read(`src/apis/${api}_api.rs`));
	while (queue.length) {
		const module = queue.pop();
		const features = featuresOfModule.get(module) ?? new Set();
		if (features.has(feature)) continue;
		featuresOfModule.set(module, features.add(feature));
		queue.push(...referencedModules(read(`src/models/${module}.rs`)));
	}
}

write(
	"src/apis/mod.rs",
	apisMod.replace(/^pub mod (\w+)_api;$/gm, (line, api) => `${cfg([featureOf(api)])}\n${line}`),
);
write(
	"src/models/mod.rs",
	modelsMod.replace(
		/^pub (?:mod |use self::)(\w+)\b.*$/gm,
		(line, module) => `${cfg([...(featuresOfModule.get(module) ?? ["full"])])}\n${line}`,
	),
);
const features = apis.map(featureOf);
write(
	"Cargo.toml",
	`${read("Cargo.toml").trimEnd()}\nfull = [${features.map((f) => `"${f}"`).join(", ")}]\n${features.map((f) => `${f} = []\n`).join("")}`,
);

for (const module of moduleOfType.values()) {
	const path = `src/models/${module}.rs`;
	write(
		path,
		withModelsImport(
			read(path)
				.replace(/#\[serde\(rename = "(\w+)"\)\]\n\s*(pub (?:r#)?\1: )/g, "$2")
				.replace(/rename = "(\w+)", (.*\n\s*pub (?:r#)?\1: )/g, "$2"),
		),
	);
}
