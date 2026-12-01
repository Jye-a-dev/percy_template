import { spawnSync } from "node:child_process";
import { getTailwindCliPath, loadEnv } from "./env.mjs";

const cwd = process.cwd();
const env = loadEnv(cwd);
const tailwindBin = getTailwindCliPath(cwd);
const isWindows = process.platform === "win32";

console.log("[build] Compiling Tailwind CSS v4 (minified)...");
const cssBuild = spawnSync(
  tailwindBin,
  ["-i", "src/styles/global.css", "-o", "src/styles/output.css", "--minify"],
  {
    cwd,
    env,
    stdio: "inherit",
    shell: isWindows,
  },
);

if (cssBuild.status !== 0) {
  process.exit(cssBuild.status ?? 1);
}

console.log("[build] Building Percy Wasm bundle with Trunk...");
const trunkBuild = spawnSync("trunk", ["build", "--release"], {
  cwd,
  env,
  stdio: "inherit",
  shell: isWindows,
});

process.exit(trunkBuild.status ?? 0);
