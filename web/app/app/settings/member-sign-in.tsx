"use client";

import { useCallback, useEffect, useState } from "react";
import { X } from "@phosphor-icons/react";
import { useHost } from "../host-provider";
import { button, ErrorNote, iconButton } from "../ui";

/**
 * Signing in as a member of this computer from the web client (docs/features/people.md):
 * redeem the invitation code the owner gave you, use the company email your directory
 * invited, or continue with one of the configured Google, Microsoft or Okta providers,
 * which opens the browser and waits for the host. The host answers with a member session
 * token, and this browser keeps it. The desktop app has the same sheet under
 * Settings, People.
 */

/** Where this browser keeps the member session it signed in with. */
const STORAGE = "codyncMemberSession";
/** How often the app asks the host whether the browser sign-in finished. */
const POLL_MS = 1500;
/** The platform label the host records for this session device. */
const PLATFORM = "web";

/** One configured OpenID Connect provider, as the sign-in screen offers it. */
interface SignInProvider {
  provider: string;
  name: string;
}

interface StartedSignIn {
  url: string;
  state: string;
}

interface MemberPerson {
  name?: string;
  email?: string | null;
}

/** What the host answers when a member signs in (`memberSignIn`, `acceptMemberInvite`). */
interface MemberSignedIn {
  token: string;
  person?: MemberPerson;
  role: "admin" | "member";
  expiresAt: number;
  hostName: string;
}

interface SignInAnswer {
  status: "pending" | "done";
  session?: MemberSignedIn;
}

function saved(): MemberSignedIn | null {
  try {
    const raw = localStorage.getItem(STORAGE);
    if (!raw) return null;
    const value = JSON.parse(raw) as MemberSignedIn;
    if (!value.token || (value.expiresAt && value.expiresAt <= Date.now())) return null;
    return value;
  } catch {
    return null;
  }
}

function reason(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

function Field({
  label,
  value,
  onChange,
  placeholder,
}: {
  label: string;
  value: string;
  onChange: (next: string) => void;
  placeholder: string;
}) {
  return (
    <label className="block">
      <span className="mb-1 block text-xs text-[var(--app-muted)]">{label}</span>
      <input
        value={value}
        onChange={(event) => onChange(event.target.value)}
        placeholder={placeholder}
        className="h-10 w-full rounded-full bg-[var(--app-panel-2)] px-4 text-sm text-[var(--app-text)] outline-none transition placeholder:text-[var(--app-faint)] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[var(--app-text)]"
      />
    </label>
  );
}

export function MemberSignInDialog({ open, onClose }: { open: boolean; onClose: () => void }) {
  const { client } = useHost();
  const [code, setCode] = useState("");
  const [email, setEmail] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [session, setSession] = useState<MemberSignedIn | null>(null);
  const [providers, setProviders] = useState<SignInProvider[]>([]);
  const [waiting, setWaiting] = useState<string | null>(null);

  const start = useCallback((found: MemberSignedIn) => {
    localStorage.setItem(STORAGE, JSON.stringify(found));
    setSession(found);
    setCode("");
    setEmail("");
    setError(null);
  }, []);

  useEffect(() => {
    if (!open) {
      setWaiting(null);
      return;
    }
    setError(null);
    setSession(saved());
    let cancelled = false;
    client
      .call<{ providers?: SignInProvider[] }>("signInSettings")
      .then((answer) => {
        if (!cancelled) setProviders(answer.providers ?? []);
      })
      .catch(() => {
        if (!cancelled) setProviders([]);
      });
    return () => {
      cancelled = true;
    };
  }, [open, client]);

  useEffect(() => {
    if (!open) return;
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") onClose();
    };
    document.addEventListener("keydown", onKey);
    const previous = document.body.style.overflow;
    document.body.style.overflow = "hidden";
    return () => {
      document.removeEventListener("keydown", onKey);
      document.body.style.overflow = previous;
    };
  }, [open, onClose]);

  // The browser finishes the provider sign-in; this asks the host for its answer until it has one.
  useEffect(() => {
    if (!open || !waiting) return;
    let cancelled = false;
    const poll = async () => {
      while (!cancelled) {
        await new Promise((resolve) => setTimeout(resolve, POLL_MS));
        if (cancelled) return;
        try {
          const answer = await client.call<SignInAnswer>("memberSignInResult", { state: waiting });
          if (answer.status === "done" && answer.session) {
            start(answer.session);
            setWaiting(null);
            return;
          }
        } catch (failure) {
          setError(reason(failure));
          setWaiting(null);
          return;
        }
      }
    };
    void poll();
    return () => {
      cancelled = true;
    };
  }, [open, waiting, client, start]);

  if (!open) return null;

  const accept = async () => {
    setBusy(true);
    try {
      start(await client.call<MemberSignedIn>("acceptMemberInvite", { code: code.trim(), name: "Codync web", platform: PLATFORM }));
    } catch (failure) {
      setError(reason(failure));
    }
    setBusy(false);
  };

  const signIn = async () => {
    setBusy(true);
    try {
      start(await client.call<MemberSignedIn>("memberSignIn", { email: email.trim(), name: "Codync web", platform: PLATFORM }));
    } catch (failure) {
      setError(reason(failure));
    }
    setBusy(false);
  };

  /** Opens the provider's page and waits for the host to finish the sign-in. */
  const signInWith = async (provider: string) => {
    setBusy(true);
    setError(null);
    try {
      const started = await client.call<StartedSignIn>("memberSignInStart", { provider, name: "Codync web", platform: PLATFORM });
      const page = window.open(started.url, "_blank");
      if (!page) throw new Error("Your browser blocked the sign-in window. Allow pop-ups for this page, then try again.");
      page.opener = null;
      setWaiting(started.state);
    } catch (failure) {
      setError(reason(failure));
    }
    setBusy(false);
  };

  const signOut = () => {
    localStorage.removeItem(STORAGE);
    setSession(null);
  };

  const name = session?.person?.name ?? "Member";
  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/55 p-2 backdrop-blur-sm sm:p-6"
      role="presentation"
      onMouseDown={(event) => {
        if (event.target === event.currentTarget) onClose();
      }}
    >
      <div
        role="dialog"
        aria-modal="true"
        aria-label="Sign in as a member"
        className="app-rise flex max-h-[92dvh] w-full max-w-md flex-col overflow-hidden rounded-3xl bg-[var(--app-panel)] shadow-[var(--app-shadow)]"
      >
        <header className="flex shrink-0 items-center gap-3 px-4 py-3">
          <h2 className="min-w-0 flex-1 truncate text-sm font-semibold text-[var(--app-text)]">Sign in as a member</h2>
          <button type="button" className={iconButton()} aria-label="Close" onClick={onClose}>
            <X size={18} />
          </button>
        </header>

        <div className="min-h-0 flex-1 space-y-4 overflow-y-auto px-4 pb-4">
          {session ? (
            <>
              <div>
                <p className="text-sm font-semibold text-[var(--app-text)]">{name}</p>
                <p className="text-xs text-[var(--app-muted)]">
                  {session.role === "admin" ? "Admin on this computer" : "Member on this computer"}
                  {session.hostName ? ` · ${session.hostName}` : ""}
                </p>
                {session.person?.email ? <p className="text-xs text-[var(--app-faint)]">{session.person.email}</p> : null}
              </div>
              <p className="text-xs leading-relaxed text-[var(--app-faint)]">
                This browser keeps your member session. The owner can end it in People.
              </p>
              <button type="button" className={button("quiet")} onClick={signOut}>
                Sign out
              </button>
            </>
          ) : (
            <>
              {providers.length ? (
                <div className="space-y-2">
                  <p className="text-xs text-[var(--app-muted)]">Sign in with your company account.</p>
                  <div className="flex flex-wrap gap-2">
                    {providers.map((item) => (
                      <button
                        key={item.provider}
                        type="button"
                        className={button("quiet")}
                        disabled={busy || waiting !== null}
                        onClick={() => void signInWith(item.provider)}
                      >
                        {item.name}
                      </button>
                    ))}
                  </div>
                  {waiting ? (
                    <div className="flex flex-wrap items-center gap-2">
                      <p className="text-xs text-[var(--app-muted)]">Finish signing in in your browser, then come back.</p>
                      <button type="button" className={button("quiet", "sm")} onClick={() => setWaiting(null)}>
                        Cancel
                      </button>
                    </div>
                  ) : null}
                </div>
              ) : null}

              <div className="space-y-2">
                <p className="text-xs text-[var(--app-muted)]">
                  Paste the invitation code the owner gave you. It works once, and this app then acts as you.
                </p>
                <Field label="Invitation code" value={code} onChange={setCode} placeholder="Paste your code" />
                <button type="button" className={button("primary")} disabled={busy || !code.trim()} onClick={() => void accept()}>
                  {busy ? "Signing in…" : "Sign in"}
                </button>
              </div>

              <div className="space-y-2">
                <p className="text-xs text-[var(--app-muted)]">
                  Or sign in with your company email, when the owner set up company sign-in.
                </p>
                <Field label="Company email" value={email} onChange={setEmail} placeholder="person@example.com" />
                <button type="button" className={button("quiet")} disabled={busy || !email.trim()} onClick={() => void signIn()}>
                  Continue with email
                </button>
              </div>

              {error ? <ErrorNote>{error}</ErrorNote> : null}
            </>
          )}
        </div>
      </div>
    </div>
  );
}
