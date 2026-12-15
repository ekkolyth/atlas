# Bypasses an allowlist has to survive

Test redirect, fetch, and upload checks against these inputs. A check that parses with one library and fetches or renders with another usually fails at least one.

## Redirects

| Technique | Example | Why it works |
|---|---|---|
| `@` symbol | `https://legit.com@evil.com` | The browser treats `legit.com` as a username |
| Subdomain | `https://legit.com.evil.com` | `evil.com` owns the subdomain |
| Protocol-relative | `//evil.com` | Takes the current page's scheme |
| Backslash | `https://legit.com\@evil.com` | Some parsers normalize `\` to `/` |
| Script scheme | `javascript:alert(1)` | Redirect becomes XSS |
| Data URL | `data:text/html,<script>…` | Direct payload |
| Double encoding | `%252f%252fevil.com` | Decodes to `//evil.com` after two passes |
| Null byte or whitespace | `https://legit.com%00.evil.com`, `%09` | Parsers truncate or split differently |
| Fragment | `https://legit.com#@evil.com` | Libraries disagree on where the host ends |
| Homograph | `https://legіt.com` (Cyrillic і) | Looks identical; convert to Punycode before comparing |

## Server-side fetches

| Technique | Example |
|---|---|
| Decimal, octal, hex, short IPs | `http://2130706433`, `http://0177.0.0.1`, `http://0x7f.0.0.1`, `http://127.1` |
| IPv6 loopback and mapped IPv4 | `http://[::1]`, `http://[::ffff:127.0.0.1]`, `http://[::]` |
| IPv6 scope ID | `http://[fe80::1%25eth0]` |
| DNS rebinding | First resolution is public, second is internal |
| CNAME to an internal host | An attacker's domain points at an internal name |
| Redirect chain | A public URL redirects to an internal one |
| Parser confusion | `http://attacker.com#@internal` |

Cloud metadata endpoints to block: `169.254.169.254` (AWS, GCP, Azure, DigitalOcean), `metadata.google.internal`, `http://metadata`.

## Uploads

| Attack | Example | Check |
|---|---|---|
| Double or trailing extension | `shell.php.jpg`, `shell.jpg.php` | Allowlist the full final extension; allow one extension |
| Null byte | `shell.php%00.jpg` | Reject null bytes in filenames |
| Spoofed `Content-Type` | `image/jpeg` on a script | Verify magic bytes |
| Polyglot | A file valid as JPEG and JavaScript | Decode it as the expected type; reject on failure |
| SVG script | `<svg onload=…>` | Sanitize SVG or refuse it |
| XXE in Office files | Malicious DOCX or XLSX | Disable external entities in the XML parser |
| Zip slip | `../../etc/passwd` inside an archive | Resolve every extracted path under the target directory |
| Filename injection | `; rm -rf /` | Store under a random name |
| MIME sniffing | Browser guesses an executable type | Send `X-Content-Type-Options: nosniff` |

| Type | Magic bytes (hex) |
|---|---|
| JPEG | `FF D8 FF` |
| PNG | `89 50 4E 47 0D 0A 1A 0A` |
| GIF | `47 49 46 38` |
| PDF | `25 50 44 46` |
| ZIP, DOCX, XLSX | `50 4B 03 04` |
