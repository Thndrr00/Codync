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
