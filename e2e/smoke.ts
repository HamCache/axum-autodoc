import { createClient } from "./api.ts";

const baseUrl = process.env.API_URL ?? "http://localhost:3000";
const api = createClient(baseUrl);

const expect = (condition: boolean, message: string): void => {
  if (!condition) throw new Error(message);
};

const created = await api.users.post({ name: "Ann", email: "ann@example.com" });
if (created.status !== 201) throw new Error(`create returned ${created.status}`);
expect(created.data.name === "Ann", "created user has a name");
const id = created.data.id;

const duplicate = await api.users.post({ name: "Ann", email: "ann@example.com" });
if (duplicate.status !== 409) throw new Error(`duplicate returned ${duplicate.status}`);
expect(duplicate.error.value.error === "email_taken", "duplicate reports email_taken");

const invalid = await api.users.post({ name: "", email: "not-an-email" });
if (invalid.status !== 400) throw new Error(`invalid returned ${invalid.status}`);
expect(invalid.error.value.error === "validation", "invalid body reports validation");
expect(invalid.error.value.issues.length === 2, "invalid body reports two issues");

const badQuery = await api.users.get({ query: { size: 1000 } });
expect(badQuery.status === 400, "size above 100 is rejected");

const list = await api.users.get({ query: { page: 1, size: 10 } });
if (list.status !== 200) throw new Error(`list returned ${list.status}`);
expect(list.data.some((user) => user.id === id), "list contains the new user");

const found = await api.users({ id }).get();
if (found.status !== 200) throw new Error(`find returned ${found.status}`);
expect(found.data.email === "ann@example.com", "find returns the user");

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

const missing = await api.users({ id }).get();
if (missing.status !== 404) throw new Error(`missing returned ${missing.status}`);
expect(missing.error.value.error === "not_found", "deleted user is gone");

console.log("e2e smoke passed");
