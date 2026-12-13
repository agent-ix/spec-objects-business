import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const pin = JSON.parse(
  readFileSync(new URL("./semantic-provider.json", import.meta.url), "utf8"),
);
const cache = fileURLToPath(
  new URL("../node_modules/.cache/semantic-relation-provider.git", import.meta.url),
);

mkdirSync(cache, { recursive: true });
execFileSync("git", ["init", "--quiet", "--bare", cache], { stdio: "inherit" });
execFileSync(
  "git",
  ["-C", cache, "fetch", "--quiet", "--no-tags", "--depth=1", pin.repository, pin.revision],
  { stdio: "inherit" },
);
const fetched = execFileSync("git", ["-C", cache, "rev-parse", "FETCH_HEAD^{commit}"], {
  encoding: "utf8",
}).trim();
if (fetched !== pin.revision) {
  throw new Error(`Expected semantic provider ${pin.revision}, received ${fetched}`);
}
