# Security Policy

## Local-Only Security Model

`AgentStudio` is strictly **local and read-only**:

- **Zero network calls:** Neither `agent-core` nor `agent-studio` nor `agent-app` phones home, uploads telemetry, or connects to external servers.
- **No credential access:** The detector reads only local OS process tables (`sysinfo`) and structured session/state metadata (such as SQLite WAL files, JSONL event logs, and advisory locks) to infer agent status. It never parses API keys or authentication tokens.
- **No elevated privileges:** Everything runs as the regular desktop user.

## Supported Versions

| Version | Supported |
|---|---|
| `0.1.x` | Yes |

## Reporting a Vulnerability

Please **do not** report security vulnerabilities through public GitHub issues.

Instead, use **GitHub Private Vulnerability Reporting** under the **Security > Advisories** tab of this repository (`https://github.com/Cambrith/agent-studio/security/advisories/new`).

When reporting, include:

- The operating system and version (`agent-studio` / `agent-core-cli` version)
- Steps to reproduce or minimal input fixture
- Impact assessment (for example: local file parsing panic, unsafe command launch, or unintended path traversal)

You will receive an acknowledgment as soon as possible while the issue is investigated and patched.
