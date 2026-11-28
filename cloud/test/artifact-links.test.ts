import { SELF } from "cloudflare:test";
import { describe, expect, it } from "vitest";
import { artifactLinkToken, MAX_ARTIFACT_BYTES } from "../src/routes/artifact-links";
import { AUTHORITY, env, newHost, ORIGIN, type TestHost } from "./helpers";
import { signRequest } from "./ref";

async function claimedHost(): Promise<TestHost> {
  const host = await newHost();
  const owner = `user_${host.cid}`;
  await env.DB.prepare("INSERT INTO accounts(user_id, created_at) VALUES (?, 0)").bind(owner).run();
  await env.DB.prepare("UPDATE computers SET owner_user_id = ? WHERE id = ?").bind(owner, host.cid).run();
  return host;
}

const hex = (bytes: Uint8Array): string => Array.from(bytes, (byte) => byte.toString(16).padStart(2, "0")).join("");

async function digest(bytes: Uint8Array): Promise<string> {
  return hex(new Uint8Array(await crypto.subtle.digest("SHA-256", bytes)));
}

function signed(host: TestHost, method: string, path: string, body?: Uint8Array): Promise<Response> {
  return SELF.fetch(ORIGIN + path, {
    method,
    headers: { "Codync-Sig": signRequest(host.sign, { method, authority: AUTHORITY, pathAndQuery: path, body }) },
    body,
  });
}

async function create(host: TestHost, html = new TextEncoder().encode("<!doctype html><title>Public</title><h1>Hello</h1>"), days = 7) {
  const id = crypto.randomUUID();
  const artifactId = crypto.randomUUID();
  const sha256 = await digest(html);
  const path = `/v1/host/artifact-links/${id}?artifactId=${artifactId}&days=${days}&sha256=${sha256}`;
  const response = await signed(host, "PUT", path, html);
  const body = await response.json() as { id?: string; token?: string; url?: string; expiresAt?: number; error?: { code?: string } };
  return { id, artifactId, sha256, html, path, response, body };
}

describe("public artifact links", () => {
  it("serves the uploaded snapshot with safe headers", async () => {
    const host = await claimedHost();
    const created = await create(host);
    expect(created.response.status).toBe(200);
    expect(created.body.id).toBe(created.id);
    expect(created.body.token).toMatch(/^[A-Za-z0-9_-]{43}$/);
    expect(created.body.url).toBe(`${ORIGIN}/v1/share/${created.id}?t=${created.body.token}`);

    const response = await SELF.fetch(created.body.url!);
    expect(response.status).toBe(200);
    expect(response.headers.get("Content-Type")).toBe("text/html; charset=utf-8");
    expect(response.headers.get("Cache-Control")).toBe("no-store");
    expect(response.headers.get("X-Content-Type-Options")).toBe("nosniff");
    expect(response.headers.get("X-Frame-Options")).toBe("DENY");
    expect(response.headers.get("Referrer-Policy")).toBe("no-referrer");
    expect(response.headers.get("Content-Security-Policy")).toContain("sandbox allow-scripts");
    expect(response.headers.get("Content-Security-Policy")).toContain("frame-ancestors 'none'");
    expect(new Uint8Array(await response.arrayBuffer())).toEqual(created.html);

    const wrong = await SELF.fetch(`${ORIGIN}/v1/share/${created.id}?t=${"A".repeat(43)}`);
    expect(wrong.status).toBe(404);
    const missing = await SELF.fetch(`${ORIGIN}/v1/share/${created.id}`);
    expect(missing.status).toBe(404);
  });

  it("stops an expired link and a revoked link", async () => {
    const host = await claimedHost();
    const created = await create(host);
    const past = Date.now() - 1_000;
    await env.DB.prepare("UPDATE artifact_links SET expires_at = ? WHERE id = ?").bind(past, created.id).run();
    const expiredToken = await artifactLinkToken(env, created.id, host.cid, past, created.sha256);
    expect((await SELF.fetch(`${ORIGIN}/v1/share/${created.id}?t=${expiredToken}`)).status).toBe(410);

    const second = await create(host);
    expect((await SELF.fetch(second.body.url!)).status).toBe(200);
    expect((await signed(host, "DELETE", `/v1/host/artifact-links/${second.id}`)).status).toBe(200);
    expect((await SELF.fetch(second.body.url!)).status).toBe(410);
    // Revoking again is harmless: the link is already gone.
    expect((await signed(host, "DELETE", `/v1/host/artifact-links/${second.id}`)).status).toBe(200);
  });

  it("binds a token to its expiry, so a changed row refuses the old token", async () => {
    const host = await claimedHost();
    const created = await create(host);
    await env.DB.prepare("UPDATE artifact_links SET expires_at = ? WHERE id = ?").bind(Date.now() + 60_000, created.id).run();
    // The token bound the original expiry, so changing the row invalidates it.
    expect((await SELF.fetch(created.body.url!)).status).toBe(404);
  });

  it("requires a claimed active account and refuses bad uploads", async () => {
    const anonymous = await newHost();
    const unclaimed = await create(anonymous);
    expect(unclaimed.response.status).toBe(403);

    const host = await claimedHost();
    const tooBig = await create(host, new Uint8Array(MAX_ARTIFACT_BYTES + 1));
    expect(tooBig.response.status).toBe(413);

    const html = new TextEncoder().encode("<h1>Hello</h1>");
    const id = crypto.randomUUID();
    const path = `/v1/host/artifact-links/${id}?artifactId=${crypto.randomUUID()}&days=7&sha256=${"0".repeat(64)}`;
    expect((await signed(host, "PUT", path, html)).status).toBe(400);

    const badDays = await create(host, undefined, 0);
    expect(badDays.response.status).toBe(400);

    await env.DB.prepare("UPDATE accounts SET status = 'deleted' WHERE user_id = ?").bind(`user_${host.cid}`).run();
    const refused = await create(host);
    expect(refused.response.status).toBe(403);
  });

  it("has no unauthenticated listing", async () => {
    expect((await SELF.fetch(ORIGIN + "/v1/share")).status).toBe(404);
    expect((await SELF.fetch(ORIGIN + "/v1/host/artifact-links")).status).toBe(404);
    expect((await SELF.fetch(ORIGIN + "/v1/host/artifact-links/any")).status).toBe(404);
  });

  it("signs the token over the id, computer, expiry and digest", async () => {
    const host = await claimedHost();
    const token = await artifactLinkToken(env, "link", host.cid, 1_000, "0".repeat(64));
    expect(token).toMatch(/^[A-Za-z0-9_-]{43}$/);
    const variants = await Promise.all([
      artifactLinkToken(env, "other", host.cid, 1_000, "0".repeat(64)),
      artifactLinkToken(env, "link", "another-computer", 1_000, "0".repeat(64)),
      artifactLinkToken(env, "link", host.cid, 1_001, "0".repeat(64)),
      artifactLinkToken(env, "link", host.cid, 1_000, "1".repeat(64)),
    ]);
    expect(new Set([token, ...variants]).size).toBe(5);
  });
});
