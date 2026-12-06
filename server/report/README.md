# The report receiver

When someone presses **Report without an account** in Suisha and then **Send**, the report goes to this script. It files the report as an issue in a private repository that only the developer reads, and answers with the issue's number.

It runs on Cloudflare Workers at `https://suisha-report.takumi.ca/report`.

## What it does with a report

- It accepts only what Suisha sends: a title, the details the sender read and agreed to send, an optional note, an optional contact address, the Suisha version, the system and the language. Anything else in the request is dropped.
- Everything from the sender is cut to a fixed length and put into the issue as quoted or fenced text.
- It keeps no copy of the report.
- The sender's network address is used for one thing: to refuse more than a few reports a minute from the same computer. It is not stored and never becomes part of the issue.
- There is a ceiling on reports per minute and per day, so a flood cannot bury real reports.

## Settings

| Name | Kind | What it is |
|---|---|---|
| `REPORT_REPO` | text | `owner/name` of the repository that gets the issues |
| `GITHUB_APP_ID` | secret | The GitHub App that files the issues |
| `GITHUB_APP_PRIVATE_KEY` | secret | That app's private key (the `.pem` file as it was downloaded) |
| `PER_SENDER` | rate limit | 3 a minute for one sender |
| `EVERYONE` | rate limit | 10 a minute in total |
| `COUNTS` | KV namespace | Counts the reports of the day |
| `DAILY_LIMIT` | text | Reports a day, 200 if not set |

The GitHub App needs one permission, **Issues: Read and write**, and is installed only on the repository named in `REPORT_REPO`. The secrets are set in the Cloudflare dashboard and are not in this repository.

## Tests

```bash
node --test server/report/worker.test.js
```

The tests stand in for GitHub and check what is filed, what is refused, the limits, and that the sender's address never reaches the issue.
