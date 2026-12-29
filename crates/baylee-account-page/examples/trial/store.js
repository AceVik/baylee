// The sealed record, looked at from outside and from the store itself.
import init, { store_keep, store_take, store_forget } from "./baylee_account_worker.js";
await init();
const plain = Uint8Array.from({ length: 96 }, (_, i) => i + 1);
const record = () => new Promise((done) => {
  const open = indexedDB.open("baylee-account", 1);
  open.onsuccess = () => {
    const get = open.result.transaction("kept").objectStore("kept").get("session");
    get.onsuccess = () => { open.result.close(); done(get.result); };
  };
});
const list = (bytes) => (bytes ? [...bytes] : null);
if (self.location.search === "?keep") {
  await store_keep(plain, "one");
  const { key, sealed } = await record();
  const text = [...new Uint8Array(sealed)].join();
  postMessage({
    plain_in_the_record: text.includes([...plain.slice(0, 8)].join()),
    export: await crypto.subtle.exportKey("raw", key).then(() => "exported", (why) => why.name),
  });
} else {
  const own = list(await store_take("one"));
  const others = list(await store_take("two"));
  const own_after_that = list(await store_take("one"));
  await store_keep(plain, "one");
  await store_forget();
  postMessage({ own, others, own_after_that, forgotten: list(await store_take("one")) });
}
