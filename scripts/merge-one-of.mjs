// Prints the OpenAPI spec given as argument (path or URL) with each oneOf schema merged into a single
// object schema, for the languages without tagged unions. The merged schema has the properties of all
// its variants and requires those every variant requires: the tag of a tagged union, such as
// `content_type`, becomes an enum of the tags of its variants. The `oneOf`s allowing null are kept.
import fs from "node:fs";

const source = process.argv[2];
const spec = JSON.parse(/^https?:/.test(source) ? await (await fetch(source)).text() : fs.readFileSync(source, "utf8"));
const schemas = spec.components.schemas;
const resolve = (schema) => (schema.$ref ? schemas[schema.$ref.split("/").pop()] : schema);
const isUnion = (schema) => schema.oneOf && !schema.oneOf.some((variant) => variant.type === "null");

const mergeProperty = (name, a, b) => {
	if (JSON.stringify(a) === JSON.stringify(b)) return a;
	if (a.type === "string" && b.type === "string" && a.enum && b.enum) return { ...a, enum: [...a.enum, ...b.enum] };
	throw new Error(`the variants have different schemas for ${name}`);
};

for (const [name, schema] of Object.entries(schemas)) {
	if (!isUnion(schema)) continue;
	const variants = schema.oneOf.map(resolve);
	if (variants.some((variant) => variant.type !== "object" || variant.allOf || variant.oneOf)) {
		throw new Error(`${name} has a variant which is not a plain object`);
	}
	const properties = {};
	for (const variant of variants) {
		for (const [property, value] of Object.entries(variant.properties ?? {})) {
			properties[property] = property in properties ? mergeProperty(`${name}.${property}`, properties[property], value) : value;
		}
	}
	const required = variants.map((variant) => variant.required ?? []).reduce((a, b) => a.filter((p) => b.includes(p)));
	const { oneOf, ...rest } = schema;
	schemas[name] = { ...rest, type: "object", required, properties };
}

(function check(node, path) {
	if (typeof node !== "object" || node === null) return;
	if (isUnion(node)) throw new Error(`${path} is a oneOf outside of components.schemas`);
	for (const [key, value] of Object.entries(node)) check(value, `${path}/${key}`);
})(spec, "");

process.stdout.write(JSON.stringify(spec));
