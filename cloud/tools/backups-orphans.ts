#!/usr/bin/env node --experimental-strip-types
// Cloud backup maintenance by hand (docs/guides/environments-and-deployment.md): finds, and with
// `--delete`, removes ciphertext in the backups bucket that no `backups` row names. It talks to the
// real bucket and database through the Worker's local `wrangler dev` (or a deployed URL), never R2
// directly, so the same code path the 15-minute sweep uses is what runs.
//
//   node --experimental-strip-types tools/backups-orphans.ts --url http://127.0.0.1:8787 --dry-run
//   node --experimental-strip-types tools/backups-orphans.ts --url https://dev-api.codync.dev --delete
//
// The pass reads the first 1000 objects, so a bucket with more needs `--repeat` (or several runs)
// until `more` is false. `--dry-run` is the default; `--delete` must be explicit.

import { parseArgs } from "node:util";

interface Orphan {
  key: string;
  size: number;
  uploaded: string | null;
}

interface Report {
  orphans: Orphan[];
  scanned: number;
  more: boolean;
  deleted: boolean;
}

const { values } = parseArgs({
  options: {
    url: { type: "string", default: "http://127.0.0.1:8787" },
    token: { type: "string", default: process.env.CODYNC_OPS_TOKEN },
    "dry-run": { type: "boolean", default: false },
    delete: { type: "boolean", default: false },
    repeat: { type: "boolean", default: false },
    json: { type: "boolean", default: false },
  },
});

if (values["dry-run"] && values.delete) {
  console.error("Choose one of --dry-run or --delete.");
  process.exit(2);
}
if (!values.token) {
  console.error("Set CODYNC_OPS_TOKEN (the Worker's OPS_TOKEN secret) or pass --token.");
  process.exit(2);
}
const dryRun = !values.delete;

async function pass(): Promise<Report> {
  const response = await fetch(`${values.url}/internal/backups/orphans`, {
    method: "POST",
    headers: { "Content-Type": "application/json", "X-Codync-Ops": values.token ?? "" },
    body: JSON.stringify({ dryRun }),
  });
  const body = (await response.json()) as Report | { error?: { message?: string } };
  if (!response.ok) {
    const message = (body as { error?: { message?: string } }).error?.message ?? `HTTP ${response.status}`;
    throw new Error(`The worker refused: ${message}`);
  }
  return body as Report;
}

function show(report: Report): void {
  if (values.json) {
    console.log(JSON.stringify(report, null, 2));
    return;
  }
  console.log(`${dryRun ? "Would delete" : "Deleted"} ${report.orphans.length} orphaned object(s) of ${report.scanned} scanned.`);
  for (const orphan of report.orphans) {
    console.log(`  ${orphan.key}  ${orphan.size} bytes${orphan.uploaded ? `  uploaded ${orphan.uploaded}` : ""}`);
  }
  if (report.more) console.log("The bucket held more objects than one pass reads; run again (or pass --repeat).");
}

try {
  let report = await pass();
  show(report);
  while (values.repeat && report.more) {
    report = await pass();
    show(report);
    if (!report.orphans.length && !report.more) break;
  }
  if (dryRun) console.log("\nNothing was deleted. Pass --delete to remove what is listed.");
} catch (error) {
  console.error(error instanceof Error ? error.message : String(error));
  process.exit(1);
}
