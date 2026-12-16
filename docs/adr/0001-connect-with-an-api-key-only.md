# Connect with an API key only

Dashi connects to a self-hosted Umami with the URL of the server and an API key, and supports no other way to sign in. Umami has API keys since v3.4.0, so that is the oldest version we support. Username and password was rejected: it works on older servers, but brings the two-factor step and sessions that expire, while a key does not expire and can be revoked on its own.

## Consequences

- A server older than v3.4.0 refuses the key like a wrong one, so the message shown on a refusal must mention the minimum version.
- A key gives the app all the rights of its user in Umami, which has no read-only keys: the app being read-only is our promise, not something the server enforces.
