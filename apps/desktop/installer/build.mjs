// Builds the Windows installer from an already built release executable:
//   npm run tauri build -- --no-bundle -- --locked && npm run installer
// Needs NSIS 3.11 (`makensis` on PATH, or its full path in MAKENSIS). Nothing is
// downloaded: only plug-ins that ship with NSIS are used.
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, statSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const native = resolve(here, "../src-tauri");
const { version } = JSON.parse(readFileSync(join(native, "tauri.conf.json"), "utf8"));
const release = join(resolve(process.env.CARGO_TARGET_DIR ?? join(native, "target")), "release");
const executable = join(release, "nekuloader-desktop.exe");
if (!existsSync(executable)) {
  console.error(`Not found: ${executable}. Run the release build first.`);
  process.exit(1);
}
const folder = join(release, "bundle", "nsis");
mkdirSync(folder, { recursive: true });
const output = join(folder, `NekuLoader_${version}_x64-setup.exe`);
const defines = {
  VERSION: version,
  FILE_VERSION: `${version.split("-")[0]}.0`,
  EXECUTABLE: executable,
  ROOT: resolve(here, "../../.."),
  NATIVE: native,
  OUTPUT: output,
};
const result = spawnSync(
  process.env.MAKENSIS ?? "makensis",
  [
    "/V3",
    "/WX",
    "/INPUTCHARSET",
    "UTF8",
    ...Object.entries(defines).map(([name, value]) => `/D${name}=${value}`),
    join(here, "nekuloader.nsi"),
  ],
  { stdio: "inherit" },
);
if (result.error) console.error(`Could not start makensis: ${result.error.message}`);
if (result.status !== 0) process.exit(1);
console.log(`${output} (${(statSync(output).size / 1024 / 1024).toFixed(1)} MB)`);
