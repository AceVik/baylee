# Signing in and keeping the keys

[Documentation](../README.md) › Baylee in pictures

**What this is.** An ordinary sign-in from the installed client to a gateway
that accepts Baylee Central accounts. **For** players and operators who
want to know what each service learns.

**In short.** Your device signs in to Central and opens your encrypted
account locally. It asks Central for permission to enter the
gateway you chose. The gateway gets that permission and gives you a local
session. It never needs your Central password or your account key.

```mermaid
sequenceDiagram
    accDescr: The client proves the password to Central, opens the master key locally, then exchanges a signed permission at the chosen gateway for a session and a lobby ticket.
    participant C as Client
    participant B as Central
    participant G as Gateway
    C->>B: Start sign-in
    B->>C: Challenge
    C->>B: Proof
    B->>C: Session, wrapped key
    Note over C: Unwrap key
    C->>B: Ask to enter
    B->>C: Signed pass
    C->>G: Present pass
    G->>C: Session
    C->>G: Ask for ticket
    G->>C: Lobby ticket
    C->>G: Open lobby
```

## The key comes back locked

When you enrol, the client makes a random **master key**. It uses that key
to protect the account document. It also encrypts the key itself, a step
called *wrapping*. Central stores the encrypted document and the wrapped key.

At sign-in, a protocol called **OPAQUE** lets the client prove it knows the
password without sending it. The client gets the means to unwrap the key
and reads the document locally. It checks that it can restore the account
before confirming success. A separate migration path for an old account
can send its password to Central over an encrypted connection.

## What the gateway learns

The **signed pass** identifies the account to that gateway. It can include
a display name, tag and which gateway terms you accepted. The gateway checks
the signature, intended destination, purpose, time limits and revocation.
The pass gives it no key to your [private chat archive](../accounts/central-chat-sync.md).

The gateway session is for ordinary requests. To open a live connection,
the client trades its session for a short-lived **ticket**. A lobby ticket
opens the lobby once. A seat ticket belongs to one seat of one game.
[Ranked](ranked.md) uses its own ticket at Central.

## Other ways in

- **From a website to the app.** [Pairing](../central-login.md#signing-in-from-the-website)
  lets the website approve the app and seal the key for it.
- **A gateway's play page.** You approve the gateway at Central. The page
  brings back a code the gateway redeems for its own sign-in.
- **[Baylee's own play page](../central-login.md#baylees-own-page).** The
  browser signs in to Central and opens the account key locally.

[Account reference](../central-login.md) ·
[Local storage](../accounts/native-credential-store.md) ·
[Transport](../accounts/native-transport-security.md)

<details>
<summary>Where each statement is checked</summary>

Paths start at `crates/` in the repository named.

| Question | Where to check |
| --- | --- |
| What leaves the device? | Baylee `baylee-account/src/account.rs`, `login` and `restored`. Central `central-client/src/lib.rs`, `enroll` and `login` |
| Who asks for a pass? | Baylee `Account::gateway_token_for` and Central `central-client/src/session.rs`, `gateway_token` |
| What does the gateway check? | Central `central-crypto/src/jwt/claims.rs`, `GatewayClaims`. Baylee `baylee-gateway/src/central/trust.rs` and `routes.rs` |
| What does a ticket open? | [Client](../../crates/baylee-client-core/src/wsticket.rs) and [gateway](../../crates/baylee-gateway/src/wsticket.rs) |
| Which browser flow? | Baylee `baylee-account/src/account/pairing.rs`, `page.rs` and `baylee-gateway/src/central/webplay.rs`. Central `central-client/src/page.rs` and `central-web/src/islands/authorize.rs` |

</details>
