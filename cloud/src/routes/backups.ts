// Encrypted account backups (proposal 37). A signed host uploads an opaque ciphertext; the cloud
// keeps it in R2 and only its size, digest and time in D1. The key stays in the host's vault, so
// neither a database dump nor an object listing can read a backup.

import { sha256 } from "../auth";
import type { Env } from "../index";
import { ApiError, host, type Ctx } from "./common";

export const MAX_BACKUP_BYTES = 64 * 1024 * 1024;
const ID = /^bkp-[A-Za-z0-9-]{1,64}$/;
const SHA256_HEX = /^[0-9a-f]{64}$/;
const HEX = "0123456789abcdef";
const hex = (bytes: Uint8Array): string => Array.from(bytes, (byte) => HEX[byte >> 4] + HEX[byte & 15]).join("");

interface BackupRow {
  id: string;
  sha256: string;
  size: number;
  created_at: number;
}

/** A computer's backups, newest first. */
const view = (row: BackupRow) => ({ id: row.id, sha256: row.sha256, size: row.size, createdAt: row.created_at });

/** `PUT /v1/host/backups/:id?sha256=…`: one encrypted account archive. */
export async function createBackup(c: Ctx, [id]: string[]): Promise<unknown> {
  if (!ID.test(id!)) throw new ApiError("badRequest", "Invalid backup id");
  const computer = await host(c);
  const bucket = c.env.BACKUPS;
  if (!bucket) throw new ApiError("unavailable", "Backup storage is not configured", 503);
  // A backup belongs to the account the computer is in now; moving the computer starts a fresh set.
  if (!computer.owner_user_id) throw new ApiError("forbidden", "Sign in and add this computer to an account first");
  if (c.env.BACKUP_LIMITER && !(await c.env.BACKUP_LIMITER.limit({ key: `upload|${computer.id}` })).success) {
    throw new ApiError("rateLimited");
  }
  const digest = (c.url.searchParams.get("sha256") ?? "").toLowerCase();
  if (!SHA256_HEX.test(digest)) throw new ApiError("badRequest", "Invalid sha256");
  if (c.raw.length === 0) throw new ApiError("badRequest", "The backup is empty");
  if (c.raw.length > MAX_BACKUP_BYTES) throw new ApiError("tooLarge", "Backups are at most 64 MiB");
  if (hex(await sha256(c.raw)) !== digest) throw new ApiError("badRequest", "The backup's digest doesn't match");

  const existing = await c.env.DB.prepare("SELECT 1 FROM backups WHERE id = ?").bind(id).first();
  if (existing) throw new ApiError("conflict", "That backup id is already used");
  const key = `${computer.id}/${id}`;
  await bucket.put(key, c.raw, { httpMetadata: { contentType: "application/octet-stream" } });
  try {
    await c.env.DB.prepare(
      "INSERT INTO backups(id, computer_id, owner_user_id, sha256, size, created_at) VALUES (?, ?, ?, ?, ?, ?)",
    )
      .bind(id, computer.id, computer.owner_user_id, digest, c.raw.length, c.now)
      .run();
  } catch (error) {
    const winner = await c.env.DB.prepare("SELECT 1 FROM backups WHERE id = ?").bind(id).first();
    if (!winner) await bucket.delete(key);
    throw error;
  }
  return Response.json({ id, sha256: digest, size: c.raw.length, createdAt: c.now }, { headers: { "Cache-Control": "no-store" } });
}

/** `GET /v1/host/backups`: this computer's backups, newest first. */
export async function listBackups(c: Ctx): Promise<unknown> {
  const computer = await host(c);
  const { results } = await c.env.DB.prepare(
    "SELECT id, sha256, size, created_at FROM backups WHERE computer_id = ? AND owner_user_id = ? ORDER BY created_at DESC LIMIT 100",
  )
    .bind(computer.id, computer.owner_user_id)
    .all<BackupRow>();
  return Response.json({ backups: results.map(view) }, { headers: { "Cache-Control": "no-store" } });
}

/** `GET /v1/host/backups/:id`: the ciphertext, byte for byte. */
export async function downloadBackup(c: Ctx, [id]: string[]): Promise<Response> {
  if (!ID.test(id!)) throw new ApiError("notFound");
  const computer = await host(c);
  const bucket = c.env.BACKUPS;
  if (!bucket) throw new ApiError("unavailable", "Backup storage is not configured", 503);
  const row = await c.env.DB.prepare(
    "SELECT 1 FROM backups WHERE id = ? AND computer_id = ? AND owner_user_id = ?",
  )
    .bind(id, computer.id, computer.owner_user_id)
    .first();
  if (!row) throw new ApiError("notFound");
  const object = await bucket.get(`${computer.id}/${id}`);
  if (!object) throw new ApiError("gone", "This backup is gone.", 410);
  return new Response(object.body, {
    headers: { "Content-Type": "application/octet-stream", "Cache-Control": "no-store" },
  });
}

/** `DELETE /v1/host/backups/:id`: forgets a backup and its ciphertext. */
export async function deleteBackup(c: Ctx, [id]: string[]): Promise<unknown> {
  if (!ID.test(id!)) throw new ApiError("badRequest", "Invalid backup id");
  const computer = await host(c);
  const deleted = await c.env.DB.prepare("DELETE FROM backups WHERE id = ? AND computer_id = ? AND owner_user_id = ?")
    .bind(id, computer.id, computer.owner_user_id)
    .run();
  // Only the row that went away takes its ciphertext with it: object names are shared with an id
  // the account may no longer own, so a refused delete must not reach R2.
  if (deleted.meta.changes > 0 && c.env.BACKUPS) await c.env.BACKUPS.delete(`${computer.id}/${id}`);
  return Response.json({ deleted: true }, { headers: { "Cache-Control": "no-store" } });
}

/**
 * Drops backups of computers or accounts that are gone, and anything older than 90 days. A row the
 * 0009 migration kept with an empty owner (its computer had none then) has no active account to
 * join to, so it is swept here, row and ciphertext together.
 */
export async function sweepBackups(env: Env, now: number): Promise<void> {
  const bucket = env.BACKUPS;
  if (!bucket) return;
  const { results } = await env.DB.prepare(
    `SELECT b.id, b.computer_id FROM backups b
     LEFT JOIN computers c ON c.id = b.computer_id
     LEFT JOIN accounts a ON a.user_id = c.owner_user_id
     WHERE b.created_at <= ? OR c.id IS NULL OR c.status != 'active' OR a.status IS NULL OR a.status != 'active'
        OR b.owner_user_id != c.owner_user_id
     LIMIT 100`,
  )
    .bind(now - 90 * 86_400_000)
    .all<{ id: string; computer_id: string }>();
  if (!results.length) return;
  await bucket.delete(results.map((row) => `${row.computer_id}/${row.id}`));
  await env.DB.batch(results.map((row) => env.DB.prepare("DELETE FROM backups WHERE id = ?").bind(row.id)));
}

/** One ciphertext the bucket holds with no row that names it. */
export interface OrphanBackup {
  /** The R2 object key, `computerId/backupId`. */
  key: string;
  size: number;
  uploaded: string | null;
}

export interface OrphanReport {
  /** The objects a real run deletes; a dry run lists them and deletes nothing. */
  orphans: OrphanBackup[];
  /** Objects examined in this pass. */
  scanned: number;
  /** True when the bucket held more objects than one pass reads: run again for the rest. */
  more: boolean;
  /** The pass deleted them (false for a dry run). */
  deleted: boolean;
}

/**
 * `POST /internal/backups/orphans`: a dry run (or, with `{"dryRun": false}`, the real sweep) for an
 * operator over the terminal ([tools/backups-orphans.ts](../tools/backups-orphans.ts)). It deletes
 * storage, so it needs `OPS_TOKEN` (a Worker secret) in `X-Codync-Ops` and answers 404 without it:
 * unset, the route does not exist at all.
 */
export async function orphanBackups(c: Ctx): Promise<unknown> {
  const token = c.env.OPS_TOKEN;
  if (!token || c.req.headers.get("X-Codync-Ops") !== token) throw new ApiError("notFound");
  let requested: { dryRun?: unknown } = {};
  if (c.raw.length) {
    try {
      requested = JSON.parse(new TextDecoder().decode(c.raw)) as { dryRun?: unknown };
    } catch {
      throw new ApiError("badRequest", "The body isn't JSON");
    }
  }
  // Anything but an explicit `{"dryRun": false}` lists and deletes nothing.
  const report = await sweepOrphanBackups(c.env, { dryRun: requested.dryRun !== false });
  return Response.json(report, { headers: { "Cache-Control": "no-store" } });
}

/** How many objects one sweep pass reads: R2 lists at most 1000, and a page keeps the run short. */
const ORPHAN_PAGE = 1000;
/**
 * An upload writes its object before its row, so a pass leaves anything this new alone. It has to
 * outlast the upload's own request (a 120 s timeout) many times over: a retry that lands after the
 * first delete would find its ciphertext gone. Ten minutes is far longer than a 64 MiB upload takes,
 * and the 15-minute cron still clears a bucket of leftovers within the hour.
 */
const ORPHAN_GRACE_MS = 10 * 60 * 1000;
const OBJECT_KEY = /^([A-Za-z0-9_-]{1,64})\/(bkp-[A-Za-z0-9-]{1,64})$/;

/**
 * Removes ciphertext in the backups bucket that no `backups` row names: an upload whose D1 insert
 * failed after the object was written, or a delete whose row went but whose object did not. The
 * 15-minute `sweepBackups` never sees these (it starts from rows), so without this the bucket only
 * grows. Row ids are primary keys shared by every computer, so the query asks per page rather than
 * one `IN` per object; an object whose key isn't `computerId/bkp-…`, or that is younger than
 * `ORPHAN_GRACE_MS`, is left alone (another tool may own it, or its upload is still in flight).
 *
 * `now` is passed in so a test drives the grace period; the real route and the cron use `Date.now()`.
 */
export async function sweepOrphanBackups(env: Env, o: { dryRun: boolean; now?: number }): Promise<OrphanReport> {
  const bucket = env.BACKUPS;
  if (!bucket) return { orphans: [], scanned: 0, more: false, deleted: false };
  const now = o.now ?? Date.now();
  const listed = await bucket.list({ limit: ORPHAN_PAGE });
  // Objects another tool may own keep their place: only `computerId/backupId` belongs here.
  const owned = listed.objects.flatMap((object) => {
    const match = OBJECT_KEY.exec(object.key);
    const fresh = !object.uploaded || object.uploaded.getTime() > now - ORPHAN_GRACE_MS;
    return match && match[2] && !fresh ? [{ object, id: match[2]! }] : [];
  });
  const rows = new Set<string>();
  for (let i = 0; i < owned.length; i += 90) {
    const ids = owned.slice(i, i + 90).map((entry) => entry.id);
    const { results } = await env.DB.prepare(
      `SELECT id FROM backups WHERE id IN (${ids.map(() => "?").join(", ")})`,
    )
      .bind(...ids)
      .all<{ id: string }>();
    for (const row of results) rows.add(row.id);
  }
  const orphans: OrphanBackup[] = owned
    .filter((entry) => !rows.has(entry.id))
    .map(({ object }) => ({ key: object.key, size: object.size, uploaded: object.uploaded?.toISOString() ?? null }));
  if (!o.dryRun && orphans.length) await bucket.delete(orphans.map((orphan) => orphan.key));
  return { orphans, scanned: listed.objects.length, more: listed.truncated, deleted: !o.dryRun && orphans.length > 0 };
}
