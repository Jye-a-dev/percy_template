import { spawn, spawnSync } from "node:child_process";
import { getTailwindCliPath, loadEnv } from "./env.mjs";

const cwd = process.cwd();
const env = loadEnv(cwd);
const port = env.PORT;
const tailwindBin = getTailwindCliPath(cwd);
const isWindows = process.platform === "win32";

console.log(`[dev] Building Tailwind CSS v4...`);
const initialCss = spawnSync(
  tailwindBin,
  ["-i", "src/styles/global.css", "-o", "src/styles/output.css"],
  {
    cwd,
    env,
    stdio: "inherit",
    shell: isWindows,
  },
);

if (initialCss.status !== 0) {
  process.exit(initialCss.status ?? 1);
}

const cssWatcher = spawn(
  tailwindBin,
  ["-i", "src/styles/global.css", "-o", "src/styles/output.css", "--watch"],
  {
    cwd,
    env,
    stdio: "inherit",
    shell: isWindows,
  },
);

console.log(`[dev] Starting Trunk dev server at http://localhost:${port}`);
const trunk = spawn("trunk", ["serve", "--address", "0.0.0.0", "--port", port], {
  cwd,
  env,
  stdio: "inherit",
  shell: isWindows,
});

function shutdown(signal) {
  if (!cssWatcher.killed) cssWatcher.kill();
  if (!trunk.killed) trunk.kill();
  process.exit(signal === "SIGINT" ? 0 : 1);
}

process.on("SIGINT", () => shutdown("SIGINT"));
process.on("SIGTERM", () => shutdown("SIGTERM"));

trunk.on("exit", (code) => {
  if (!cssWatcher.killed) cssWatcher.kill();
  process.exit(code ?? 0);
});
