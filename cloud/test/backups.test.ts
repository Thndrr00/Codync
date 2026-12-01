// Encrypted account backups (proposal 37): a signed host stores and fetches opaque bytes. The
// cloud keeps only the digest, size and time; another computer sees none of them.

import { SELF } from "cloudflare:test";
import { describe, expect, it } from "vitest";
import { AUTHORITY, env, newHost, ORIGIN, type TestHost } from "./helpers";
import { signRequest } from "./ref";

const hex = (bytes: Uint8Array): string => Array.from(bytes, (byte) => byte.toString(16).padStart(2, "0")).join("");
const digest = async (bytes: Uint8Array) => hex(new Uint8Array(await crypto.subtle.digest("SHA-256", bytes)));

function signed(host: TestHost, method: string, path: string, body?: Uint8Array) {
  return SELF.fetch(ORIGIN + path, {
    method,
    headers: { "Codync-Sig": signRequest(host.sign, { method, authority: AUTHORITY, pathAndQuery: path, body }) },
    body,
  });
}

async function claimedHost(): Promise<TestHost> {
  const host = await newHost();
  const owner = `user_${host.cid}`;
  await env.DB.prepare("INSERT INTO accounts(user_id, created_at) VALUES (?, 0)").bind(owner).run();
  await env.DB.prepare("UPDATE computers SET owner_user_id = ? WHERE id = ?").bind(owner, host.cid).run();
  return host;
}

describe("encrypted backups", () => {
  it("stores, lists and returns the ciphertext byte for byte", async () => {
    const host = await claimedHost();
    const bytes = new TextEncoder().encode("codync-backup/v1\nnot really, but opaque");
    const id = `bkp-${crypto.randomUUID()}`;
    const sha256 = await digest(bytes);
    const created = await signed(host, "PUT", `/v1/host/backups/${id}?sha256=${sha256}`, bytes);
    expect(created.status).toBe(200);
    expect(await created.json()).toMatchObject({ id, sha256, size: bytes.length });

    const listed = await (await signed(host, "GET", "/v1/host/backups")).json() as { backups: { id: string }[] };
    expect(listed.backups.map((b) => b.id)).toContain(id);

    const downloaded = await signed(host, "GET", `/v1/host/backups/${id}`);
    expect(downloaded.status).toBe(200);
    expect(new Uint8Array(await downloaded.arrayBuffer())).toEqual(bytes);

    const deleted = await signed(host, "DELETE", `/v1/host/backups/${id}`);
    expect(deleted.status).toBe(200);
    expect((await signed(host, "GET", `/v1/host/backups/${id}`)).status).toBe(404);
  });

  it("refuses a digest that doesn't match and a body that is too empty", async () => {
    const host = await claimedHost();
    const bytes = new TextEncoder().encode("sealed");
    const id = `bkp-${crypto.randomUUID()}`;
    const wrong = await signed(host, "PUT", `/v1/host/backups/${id}?sha256=${"0".repeat(64)}`, bytes);
    expect(wrong.status).toBe(400);
    const empty = await signed(host, "PUT", `/v1/host/backups/${id}?sha256=${await digest(new Uint8Array())}`);
    expect(empty.status).toBe(400);
  });

  it("keeps one computer's backups away from another", async () => {
    const first = await claimedHost();
    const second = await newHost();
    const bytes = new TextEncoder().encode("only mine");
    const id = `bkp-${crypto.randomUUID()}`;
    await signed(first, "PUT", `/v1/host/backups/${id}?sha256=${await digest(bytes)}`, bytes);
    expect((await signed(second, "GET", `/v1/host/backups/${id}`)).status).toBe(404);
    const listed = await (await signed(second, "GET", "/v1/host/backups")).json() as { backups: unknown[] };
    expect(listed.backups).toEqual([]);
  });

  it("does not hand an old account's backups to the account a computer moved to", async () => {
    const host = await claimedHost();
    const bytes = new TextEncoder().encode("the old account's data");
    const id = `bkp-${crypto.randomUUID()}`;
    await signed(host, "PUT", `/v1/host/backups/${id}?sha256=${await digest(bytes)}`, bytes);
    await env.DB.prepare("UPDATE computers SET owner_user_id = ? WHERE id = ?").bind(`other_${host.cid}`, host.cid).run();
    const listed = await (await signed(host, "GET", "/v1/host/backups")).json() as { backups: unknown[] };
    expect(listed.backups).toEqual([]);
    expect((await signed(host, "GET", `/v1/host/backups/${id}`)).status).toBe(404);
  });

  it("keeps the ciphertext when the row is not this account's to delete", async () => {
    const host = await claimedHost();
    const bytes = new TextEncoder().encode("the old account's data");
    const id = `bkp-${crypto.randomUUID()}`;
    await signed(host, "PUT", `/v1/host/backups/${id}?sha256=${await digest(bytes)}`, bytes);
    // Same computer, another account: the delete removes no row, so the ciphertext stays put.
    await env.DB.prepare("UPDATE computers SET owner_user_id = ? WHERE id = ?").bind(`other_${host.cid}`, host.cid).run();
    expect((await signed(host, "DELETE", `/v1/host/backups/${id}`)).status).toBe(200);
    expect(await env.DB.prepare("SELECT 1 FROM backups WHERE id = ?").bind(id).first()).not.toBeNull();
    expect(await env.BACKUPS!.get(`${host.cid}/${id}`)).not.toBeNull();
  });

  it("needs a signed request", async () => {
    const response = await SELF.fetch(`${ORIGIN}/v1/host/backups`);
    expect(response.status).toBe(401);
  });
});
