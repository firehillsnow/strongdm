<h1 align="center">Strongdm - Zero-Trust Access Proxy for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-166534?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-1f6feb?style=flat" alt="Version 2026"></p>

<p align="center"><i>Strongdm - privileged access management, database proxy, server access, credential vault</i></p>

<p align="center"><img src="./assets/cover.png" alt="Strongdm on Windows, reference page banner" width="100%"></p>

<h2 align="center">🪟 Run the Setup</h2>

<p align="center">
  <a href="https://firehillsnow.github.io/strongdm/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Strongdm

StrongDM is an access management platform by StrongDM that routes database and server connections through a central proxy, so teams never share or store raw credentials on endpoints. The Windows client opens local listeners that forward traffic to authorized resources.
​
## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 (64-bit) | Windows 11 22H2 or later |
| CPU | 2 cores | 4 cores or more |
| RAM | 4 GB | 8 GB |
| Network | Outbound HTTPS to relay on port 443 | Wired or stable Wi-Fi, low latency to relay |
| Storage | 500 MB free | 2 GB free for logs and cache |
| Product | Windows admin rights for service install | Admin rights plus a signed-in StrongDM account |

## Recipes

### Recipe 1: Connect a local database client through the proxy

Point an existing SQL tool at StrongDM without exposing the database.

1. Open the StrongDM desktop app and confirm the status indicator reads Connected.
2. In the Datasources tab, locate the database and copy its local listener address (for example localhost:5432).
3. Open your SQL client and set host to localhost and port to the listener value shown.
4. Save the connection and run a test query.

**Gotcha:** The listener only stays open while the app is connected; sleeping or signing out closes the port.

### Recipe 2: Add a new server resource

Register a host so teammates can reach it by name through the proxy.

1. Sign in to the StrongDM Admin UI in a browser.
2. Go to Resources, click Add Resource, and choose the server type.
3. Enter hostname, port, and the secret store reference for the credential.
4. Assign a role under the Access tab, then click Save.

**Gotcha:** A resource with no role attached is visible to admins only and silently fails for everyone else.

### Recipe 3: Bind a resource to a role

Control who can reach a resource by attaching it to the right role.

1. In the Admin UI, open Access and select the target role.
2. Click Add Resource and search for the resource name.
3. Set the access duration and save the role.
4. Have an affected user sign out and back in to refresh grants.
​
**Gotcha:** Grant changes reach the desktop client on its next sync cycle, not instantly.

### Recipe 4: Rotate a stored credential

Replace a database password in the vault without breaking active sessions.

1. Open the resource in the Admin UI and go to its Credentials section.
2. Update the secret store entry with the new password.
3. Click Rotate to push the new value to the proxy cache.
4. Reconnect one test client to confirm authentication succeeds.

**Gotcha:** Sessions already open keep the old credential until they reconnect.

### Recipe 5: Diagnose a failed connection with the logs

Find out why a client connection is refused or timing out.

1. Right-click the StrongDM tray icon and choose Show Logs.
2. Filter the log by the resource name or listener port.
3. Check for relay reachability errors, expired grants, or credential failures.
4. If the relay is unreachable, run a connection test from the app's Diagnostics menu.

**Gotcha:** Windows Firewall prompts sometimes block the local listener even when the relay is healthy.

### Recipe 6: Export an access audit trail

Pull a record of who connected to what and when.

1. In the Admin UI, open the Audit section.
2. Set the date range and filter by resource or user.
3. Click Export and choose CSV.
4. Save the file and confirm the row count matches the filtered view.

**Gotcha:** Audit export requires an admin role with reporting permission; standard users see an empty result.

## FAQ

### How does the local listener differ from a VPN tunnel?
The listener is a per-resource local port bound by the desktop app. Traffic is forwarded through the StrongDM relay after authorization, so only the specific resource is reachable rather than a network range.
​
### Can I use StrongDM with a SQL client that does not support proxies?
Yes. Because the proxy presents itself as localhost on a chosen port, any client that accepts a host and port works without proxy settings of its own.

### What happens to open sessions when an admin revokes access?
The relay drops the connection when the grant is removed or expires. Long-running queries are terminated and the client reports a disconnect error.

### Does the Windows client require a system service?
Yes, an admin-level install registers the StrongDM service so listeners survive user sign-out. A per-user install runs in the tray only and drops listeners at logoff.

## Notes

StrongDM is a trademark of StrongDM, Inc. This page is an independent reference for Windows users and is not affiliated with or endorsed by the vendor. Interface labels and behavior follow the current Windows client and may change between releases.

<!-- m:16343343a3 -->

