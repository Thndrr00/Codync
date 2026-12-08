# Sign-in providers: Google, Microsoft and Okta

A member can sign in to a computer with the identity provider their company
already runs. Codync speaks OpenID Connect (authorization code + PKCE), so the
provider verifies the person and Codync only decides what they may do on this
computer. The implementation is `host/src/members/signin/`; member accounts
themselves are described in [People and member accounts](../features/people.md).

Google, Microsoft and Okta are the three named providers. Any other OpenID
Connect provider still works through the company-email path
(`memberSignIn`), where the owner names the issuer and its email domains.

## Configure a provider

Settings → Sign-in providers (or the `setSignInProvider` method) saves one
provider. Each has:

| Field | Meaning |
| --- | --- |
| `provider` | `google`, `microsoft` or `okta`. |
| `clientId` | The application's client id at the provider. Required. |
| `clientSecret` | The application's client secret. Required, written to the vault, and never returned by any method. |
| `issuer` | The issuer address. Required. Google defaults to `https://accounts.google.com`, Microsoft to `https://login.microsoftonline.com/common/v2.0`; Okta has no default, because it is the company's own address. |
| `scopes` | The scopes asked for. Default `openid email profile`; `openid` is always required. |

`remove: true` with a provider deletes it and its saved secret. A provider with a
missing part is refused when it is saved, with a sentence naming the part
("Google sign-in needs its client secret."), never at somebody's first attempt to
sign in. Saving fetches the issuer's
`/.well-known/openid-configuration` and keeps the authorization, token and
userinfo endpoints it names; a document naming another issuer (or none), or no
https endpoint, is refused.

Register this callback with the provider:

```
http://127.0.0.1:<host port>/signin/callback
```

`signInSettings` returns the callback address, the configured providers (by
name, client id, issuer, scopes and whether a secret is saved), and the
administrator emails. A computer with no provider keeps the invitation and
company-email paths and offers no provider.

## Signing in

1. `memberSignInStart {provider, name, platform}` makes a `state`, a PKCE
   verifier and a `nonce`, keeps them in the host for ten minutes, and answers
   with the consent URL and the `state`.
2. The browser consents and returns to `/signin/callback`. The host checks the
   `state` (single use), any `iss` the provider names (RFC 9207), trades the code
   at the token endpoint with the verifier, and checks the ID token's issuer,
   audience, nonce and expiry.
3. The provider's own `userinfo` endpoint is read with the access token over TLS.
   Its `sub` must match the ID token's, so an access token issued to another
   person cannot sign this one in, and its verified email is the account's. If
   `userinfo` can't be reached or read, the sign-in is refused with a sentence
   saying so.
4. The person is found by verified email and the ordinary member session is
   started (`start_session`): a device row with Control scope and its bearer
   token, exactly as an invitation does.
5. `memberSignInResult {state}` answers `{status: "pending"}` until then, and
   once with the session (or the refusal). No token ever travels in a URL.

The callback is loopback only: the browser and the host are on the same
computer, as with the existing member sign-in.

## Who gets in

- An email on the administrator list (`setSignInAdmins`) signs in as an admin
  every time. The list is read again at each sign-in, so an edit takes effect at
  that person's next sign-in. A person named there is created if they don't
  exist and promoted if they were a member.
- Anyone else must already be a person on this computer: invited, created by
  SCIM, or added in People. An unknown email is refused with "No member with
  that email has been invited on this computer." Sign-in never creates an
  ordinary member, and it never grants a role the People screen doesn't show.

## Microsoft's email claims

A multi-tenant Microsoft registration may send no `email` claim. Codync reads
`email` from `userinfo`, and when it is missing, `upn` and then
`preferred_username`. If none of the three is a usable address, sign-in is refused
and the reason is logged: add `email` as an optional claim, or use the
directory's GUID as the issuer so only that directory is admitted. With `common`
as the issuer, the ID token's issuer names the signing-in directory rather than
`common`; that tenant segment is allowed to differ while the fixed host and
`/v2.0` suffix still match.

## Security notes

- The client secret is sealed in the computer's vault
  (`member.signin.<provider>.clientSecret`) and is never part of a settings
  document or an answer. The audit line for a change names the provider only.
- PKCE means the authorization code is useless without the verifier, which never
  leaves the host.
- The ID token's signature is not checked separately: it arrives from the
  issuer's TLS token endpoint as the answer to the code exchange, and the
  issuer, audience, nonce and expiry bind it to this sign-in. The account is
  then confirmed by the provider's `userinfo` endpoint, read with the access
  token over TLS: its `sub` must match the token's, and its email (with
  `email_verified`, when the provider states it) is the account's.
- A member session is still a Control-scoped device on this computer's local
  API; the E2E channel is how a phone pairs instead.

## Methods

| Method | Who | What |
| --- | --- | --- |
| `signInSettings` | this computer | providers, administrator emails, callback URL |
| `setSignInProvider` | this computer | save or remove one provider |
| `setSignInAdmins` | this computer | replace the administrator emails |
| `memberSignInStart` | this computer | the consent URL and its state |
| `memberSignInResult` | this computer | pending, the session, or the refusal |

All five are loopback only (`api/devices.rs`). The desktop app and the web
client, through its loopback bridge, offer them; the phone apps pair instead of
signing in.
