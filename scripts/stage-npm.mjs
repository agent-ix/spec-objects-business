#!/usr/bin/env node
// Stage the Filament-module payload for npm packaging.
//
// Non-destructive: copies manifest.yaml + schemas/ + skeletons/ from the inner
// `spec_*` Python package dir up to the repo root, so the published npm tarball
// IS the module root (manifest.yaml at the top, schema refs resolve relative to
// it). The inner dir remains the single source of truth; the staged copies are
// gitignored. Runs automatically via the `prepack` script before `npm pack` /
// `npm publish`. Node built-ins only, zero dependencies.
import {
  existsSync,
  readdirSync,
  statSync,
  rmSync,
  cpSync,
  readFileSync,
  writeFileSync,
} from "node:fs";
import { join, dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");

// Locate the inner module dir: a `spec_*` directory containing manifest.yaml.
const inner = readdirSync(root).find(
  (name) =>
    /^spec_/.test(name) &&
    statSync(join(root, name)).isDirectory() &&
    existsSync(join(root, name, "manifest.yaml")),
);
if (!inner) {
  console.error("stage-npm: no inner spec_* dir with manifest.yaml found");
  process.exit(1);
}

const PAYLOAD = ["manifest.yaml", "schemas", "skeletons"];

// `--clean` (run from `postpack`) removes the staged copies again. Leaving them
// behind puts a `manifest.yaml` at the repository root, which every Filament
// tool then discovers as a second module — quire's scoped module search finds
// the root "module" and stops merging the installed module set, so an unrelated
// `quire validate` in this repo fails with "no archetype registered".
// `--if-dependency` (the `prepare` script): npm runs `prepare` for a git dependency,
// which has no `prepack`, so a `git+https://...#vX.Y.Z` install gets the payload staged.
// A plain `npm ci` in this repository runs it too, with INIT_CWD set to this directory;
// that stages nothing, because staged copies at the root make quire find a second module.
if (
  process.argv.includes("--if-dependency") &&
  resolve(process.env.INIT_CWD ?? "") === resolve(root)
) {
  process.exit(0);
}

if (process.argv.includes("--clean")) {
  for (const item of PAYLOAD) {
    const target = join(root, item);
    if (existsSync(target)) {
      rmSync(target, { recursive: true, force: true });
      console.log(`stage-npm: removed staged ${item}`);
    }
  }
  process.exit(0);
}

for (const item of PAYLOAD) {
  const from = join(root, inner, item);
  if (!existsSync(from)) continue;
  const to = join(root, item);
  rmSync(to, { recursive: true, force: true });
  cpSync(from, to, { recursive: true });
  console.log(`stage-npm: ${inner}/${item} -> ${item}`);
}

// Version sync: when packing from a CI tag (vX.Y.Z), stamp package.json so the
// tarball is named/published at the tag version. No-op locally (no env / no match).
const m = (process.env.GITHUB_REF_NAME ?? "").match(
  /^v?(\d+\.\d+\.\d+(?:[-+].+)?)$/,
);
if (m) {
  const pkgPath = join(root, "package.json");
  const pkg = JSON.parse(readFileSync(pkgPath, "utf8"));
  if (pkg.version !== m[1]) {
    pkg.version = m[1];
    writeFileSync(pkgPath, JSON.stringify(pkg, null, 2) + "\n");
    console.log(`stage-npm: version -> ${m[1]}`);
  }
}
