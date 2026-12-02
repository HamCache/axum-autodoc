import { createClient } from "./api.ts";

const baseUrl = process.env.API_URL ?? "http://localhost:3000";
const api = createClient(baseUrl);

const expect = (condition: boolean, message: string): void => {
  if (!condition) throw new Error(message);
};

const within = <T>(work: Promise<T>, what: string, ms = 10_000): Promise<T> => {
  let timer: ReturnType<typeof setTimeout> | undefined;
  const deadline = new Promise<never>((_, reject) => {
    timer = setTimeout(() => reject(new Error(`${what} timed out after ${ms} ms`)), ms);
  });
  return Promise.race([work, deadline]).finally(() => clearTimeout(timer));
};

const feed = await api.users.events.get();
if (feed.status !== 200) throw new Error(`events returned ${feed.status}`);
const seen: string[] = [];
const reading = (async () => {
  for await (const event of feed.data) {
    seen.push(event.type);
    if (seen.length === 2) break;
  }
})();

const created = await api.users.post({ name: "Ann", email: "ann@example.com" });
if (created.status !== 201) throw new Error(`create returned ${created.status}`);
expect(created.data.name === "Ann", "created user has a name");
expect(created.data.created_at instanceof Date, "created_at is revived as a Date");
expect(Math.abs(Date.now() - created.data.created_at.getTime()) < 60_000, "created_at is the creation time");
const id = created.data.id;

const duplicate = await api.users.post({ name: "Ann", email: "ann@example.com" });
if (duplicate.status !== 409) throw new Error(`duplicate returned ${duplicate.status}`);
expect(duplicate.error.value.error === "email_taken", "duplicate reports email_taken");

const invalid = await api.users.post({ name: "", email: "not-an-email" });
if (invalid.status !== 400) throw new Error(`invalid returned ${invalid.status}`);
expect(invalid.error.value.error === "validation", "invalid body reports validation");
expect(invalid.error.value.issues.length === 2, "invalid body reports two issues");

const avatar = await api.users({ id }).avatar.post({
  image: new Blob(["png bytes"], { type: "image/png" }),
  caption: "me",
});
if (avatar.status !== 201) throw new Error(`avatar returned ${avatar.status}`);
expect(avatar.data.bytes === 9 && avatar.data.caption === "me", "avatar reports what was uploaded");
expect(avatar.data.content_type === "image/png", `avatar content type was ${avatar.data.content_type}`);

const noAvatar = await api.users({ id: "00000000-0000-4000-8000-000000000000" }).avatar.post({
  image: new Blob(["x"]),
});
expect(noAvatar.status === 404, "avatar for a missing user is 404");

const session = await api.session.get({
  headers: { "x-request-id": "req-12345", cookie: "sid=abcdef123; theme=2" },
});
if (session.status !== 200) throw new Error(`session returned ${session.status}`);
expect(session.data.sid === "abcdef123" && session.data.theme === 2, "session reads the cookies");
expect(session.data.request_id === "req-12345", "session reads the headers");

const noSession = await api.session.get({ headers: { "x-request-id": "req-12345" } });
expect(noSession.status === 400, "session without cookies is rejected");

const badQuery = await api.users.get({ query: { size: 1000 } });
expect(badQuery.status === 400, "size above 100 is rejected");

const list = await api.users.get({ query: { page: 1, size: 10 } });
if (list.status !== 200) throw new Error(`list returned ${list.status}`);
expect(list.data.some((user) => user.id === id), "list contains the new user");

const found = await api.users({ id }).get();
if (found.status !== 200) throw new Error(`find returned ${found.status}`);
expect(found.data.email === "ann@example.com", "find returns the user");
expect(found.data.created_at.getTime() === created.data.created_at.getTime(), "find returns the same created_at");

const anonymous = await api.users({ id }).delete();
if (anonymous.status !== 401) throw new Error(`anonymous delete returned ${anonymous.status}`);
expect(anonymous.error.value.error === "unauthorized", "delete without token is unauthorized");

const token = await api.auth.token.post({ name: "admin" });
if (token.status !== 200) throw new Error(`token returned ${token.status}`);

const authed = createClient(baseUrl, {
  headers: () => ({ authorization: `Bearer ${token.data.token}` }),
});
const deleted = await authed.users({ id }).delete();
expect(deleted.status === 204 && deleted.data === null, "authorized delete succeeds");

await within(reading, "the event feed");
expect(seen.join() === "created,deleted", `events were ${seen.join()}`);

const chat = api.chat.subscribe();
const replies: { number: number; text: string }[] = [];
await within(
  new Promise<void>((resolve, reject) => {
    chat
      .on("open", () => {
        chat.send({ text: "hello" });
        chat.send({ text: "again" });
      })
      .on("message", (reply) => {
        replies.push(reply);
        if (replies.length === 2) resolve();
      })
      .on("close", () => {
        if (replies.length < 2) reject(new Error(`socket closed after ${replies.length} replies`));
      })
      .on("error", () => reject(new Error("socket failed")));
  }),
  "the chat",
);
chat.close();
expect(replies[0]?.number === 1 && replies[1]?.text === "again", "chat answers every message in order");

const missing = await api.users({ id }).get();
if (missing.status !== 404) throw new Error(`missing returned ${missing.status}`);
expect(missing.error.value.error === "not_found", "deleted user is gone");

console.log("e2e smoke passed");
