# Security

Wallet and key tools are unaudited development software. Do not use them with real funds. Brain wallets are unsafe for real funds.

- Keys, seeds and signing material must stay on-device.
- Never put secrets in issues, pull requests, logs or URLs.
- `.env` is private and Git-ignored; `.env.example` contains blank credentials.
- Ignore rules do not remove secrets already committed to Git history.
- Published keys and mnemonics in tests are public fixtures, never funding keys.

## Report a vulnerability

Email **info@qbitcoin.live** privately with the affected version, impact and minimal reproduction. Never include wallet secrets. Do not open a public issue with exploit details.

## Before publishing changes

Review the diff and scan files plus history with [Gitleaks](https://github.com/gitleaks/gitleaks):

```sh
gitleaks git --redact=100 --log-opts="--all"
```

If a real credential was committed, revoke or rotate it before publishing; deleting its current file is insufficient.
