#!/usr/bin/env node
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { build } from "esbuild";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const readArg = (name, fallback) => {
  const index = args.indexOf(name);
  return index === -1 ? fallback : args[index + 1];
};
const deploymentProfile = readArg("--deployment-profile", "standalone");
const environment = readArg("--environment", "development");
const requestedProfileId = `${deploymentProfile}.${environment}`;

const source = path.join(
  root,
  "config/mini-program",
  `runtime-env.${requestedProfileId}.json`,
);
if (!fs.existsSync(source)) {
  throw new Error(`missing runtime env config: ${requestedProfileId}`);
}
const env = JSON.parse(fs.readFileSync(source, "utf8"));

// Profile files are materialized by the workspace client-env pipeline, which
// writes the canonical `SDKWORK_*` keys (no camelCase aliases). Older scaffold
// output used `profileId`/`appstoreAppApiBaseUrl`; accept both so a
// materialized profile never builds an empty runtime document.
const profileId = env.profileId ?? env.SDKWORK_PROFILE_ID ?? requestedProfileId;
const environmentName = env.SDKWORK_ENVIRONMENT ?? environment;
let appstoreAppApiBaseUrl =
  env.appstoreAppApiBaseUrl ?? env.SDKWORK_APPSTORE_APP_API_BASE_URL;
if (!appstoreAppApiBaseUrl) {
  const componentConfigPath = path.join(root, "etc/sdkwork.deployment.config.json");
  const componentConfig = JSON.parse(fs.readFileSync(componentConfigPath, "utf8"));
  const parentConfigPath = path.resolve(
    path.dirname(componentConfigPath),
    componentConfig.parentDeploymentConfig,
  );
  const deployment = JSON.parse(fs.readFileSync(parentConfigPath, "utf8"));
  const environmentConfig = deployment.environments?.[environmentName];
  const origin =
    deploymentProfile === "cloud"
      ? String(environmentConfig?.cloudApiBaseUrl ?? "").split(";")[0]
      : environmentConfig?.applicationOrigin;
  if (!origin) {
    throw new Error(
      `cannot derive the app-api base URL for ${profileId}: no applicationOrigin/cloudApiBaseUrl in ${parentConfigPath}`,
    );
  }
  appstoreAppApiBaseUrl = `${origin.replace(/\/+$/u, "")}/app/v3/api`;
}

fs.mkdirSync(path.join(root, "src/runtime"), { recursive: true });

const define = {
  __SDKWORK_RUNTIME_ENV__: JSON.stringify({
    SDKWORK_PROFILE_ID: profileId,
    SDKWORK_APPSTORE_APP_API_BASE_URL: appstoreAppApiBaseUrl,
  }),
};

await build({
  entryPoints: [path.join(root, "src/bootstrap/runtime.ts")],
  outfile: path.join(root, "src/runtime/appstore-app.js"),
  bundle: true,
  format: "cjs",
  platform: "neutral",
  target: "es2021",
  define,
});

fs.writeFileSync(
  path.join(root, "src/runtime/runtime-env.js"),
  `module.exports = ${JSON.stringify(
    {
      SDKWORK_PROFILE_ID: profileId,
      SDKWORK_APPSTORE_APP_API_BASE_URL: appstoreAppApiBaseUrl,
    },
    null,
    2,
  )};\n`,
);

fs.writeFileSync(
  path.join(root, "src/runtime/build-manifest.json"),
  `${JSON.stringify(
    { profileId, deploymentProfile, environment, runtimeTarget: "mini-program-weixin" },
    null,
    2,
  )}\n`,
);

console.log(`mini program runtime built for ${profileId}`);
