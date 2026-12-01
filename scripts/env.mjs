import fs from "node:fs";
import path from "node:path";

/**
 * Parse .env file and merge into env without overriding existing process.env values.
 * Priority: process.env > .env > defaults.
 */
export function loadEnv(cwd = process.cwd()) {
  const envPath = path.join(cwd, ".env");
  const fileEnv = {};

  if (fs.existsSync(envPath)) {
    const content = fs.readFileSync(envPath, "utf8");
    for (const rawLine of content.split(/\r?\n/)) {
      const line = rawLine.trim();
      if (!line || line.startsWith("#")) continue;

      const eqIndex = line.indexOf("=");
      if (eqIndex === -1) continue;

      const key = line.slice(0, eqIndex).trim();
      let value = line.slice(eqIndex + 1).trim();

      if (
        (value.startsWith('"') && value.endsWith('"')) ||
        (value.startsWith("'") && value.endsWith("'"))
      ) {
        value = value.slice(1, -1);
      }

      if (key) {
        fileEnv[key] = value;
      }
    }
  }

  const merged = { ...fileEnv };
  for (const [key, value] of Object.entries(process.env)) {
    if (value !== undefined && value !== "") {
      merged[key] = value;
    }
  }

  const port = String(merged.PORT || "5000");
  merged.PORT = port;
  merged.APP_URL = merged.APP_URL || `http://localhost:${port}`;
  merged.API_BASE_URL = merged.API_BASE_URL || "http://localhost:8000/api";

  return merged;
}

export function getTailwindCliPath(cwd = process.cwd()) {
  const binName = process.platform === "win32" ? "tailwindcss.cmd" : "tailwindcss";
  return path.join(cwd, "node_modules", ".bin", binName);
}
