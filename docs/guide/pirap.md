---
title: "Call your axum API from Pirap"
description: "Pirap is the sister project of axum-autodoc. It is an API client for macOS, in development, designed to import the OpenAPI document your axum app serves and send its requests."
faq:
  - q: Can I use Pirap today?
    a: No. Pirap is in development and has no release. Its documentation has a status page that says what each phase brings.
  - q: Does axum-autodoc need Pirap?
    a: No. The document axum-autodoc serves is standard OpenAPI, so any client that reads the version you serve can import it. The default is 3.2.0.
---

# Call your axum API from Pirap

[Pirap](https://pirap.hamcache.work/) is the sister project of axum-autodoc. It is an API client for macOS that keeps requests, tests and history as files in a folder you choose. Pirap is in development and has no release yet, so this page describes what it is designed to do. Its [status page](https://pirap.hamcache.work/guide/status) says what each phase brings.

## Import the document

Import is planned for Pirap 0.3.0. Start your app and import this URL:

```text
http://localhost:3000/openapi/json
```

`/openapi/json` is the default path, and [Documentation page](/guide/documentation-page) shows how to change it. The host and port are your app's own. Pirap is designed to read all three versions axum-autodoc can serve: 3.2, 3.1 and 3.0.

## What Pirap reads

| axum-autodoc documents | Pirap is designed to turn it into |
| --- | --- |
| Routes, parameters and bodies | Requests with example values |
| [Authentication](/guide/auth) | The matching auth settings |
| [Event streams](/guide/event-streams) | A stream you can open and follow |
| [WebSockets](/guide/websockets) | A conversation you can send messages in |
| [Webhooks](/guide/webhooks) | A sample you can send to your own receiver |

[Use with axum-autodoc](https://pirap.hamcache.work/guide/axum-autodoc) in the Pirap docs has the same steps from the other side.

## Until Pirap is released

The document also works with the [reference page](/guide/documentation-page) your app serves, the [TypeScript client](/guide/typescript-client) and any tool that imports the OpenAPI version you serve. The default is 3.2.0, and [`.spec_version(..)`](/guide/compatibility#openapi-versions) selects 3.1.0 or 3.0.3.

## Common questions

<Faq />
