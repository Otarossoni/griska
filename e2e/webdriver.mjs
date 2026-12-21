// The little of WebDriver that the tests use, over its HTTP protocol, without dependencies.

const ELEMENT = "element-6066-11e4-a52e-4f735466cecc";

async function request(method, path, body) {
  const response = await fetch(`http://127.0.0.1:4444${path}`, {
    method,
    headers: { "content-type": "application/json" },
    body: body === undefined ? undefined : JSON.stringify(body),
  });
  const { value } = await response.json();
  if (!response.ok) throw new Error(`${method} ${path}: ${value?.message ?? response.status}`);
  return value;
}

export const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

/** Opens the app. Each session starts it again, with the data of the run. */
export async function openApp(application) {
  const { sessionId } = await request("POST", "/session", {
    capabilities: { alwaysMatch: { "tauri:options": { application } } },
  });
  const base = `/session/${sessionId}`;

  const session = {
    /** Runs a function in the page. Its arguments must be JSON. */
    run: (fn, ...args) =>
      request("POST", `${base}/execute/sync`, { script: `return (${fn}).apply(null, arguments)`, args }),
    /** Runs an async function in the page, as `run`. */
    runAsync: (fn, ...args) =>
      request("POST", `${base}/execute/async`, {
        script: `const done = arguments[arguments.length - 1];
          Promise.resolve((${fn}).apply(null, Array.from(arguments).slice(0, -1)))
            .then((value) => done({ value }), (error) => done({ error: String(error) }));`,
        args,
      }).then((result) => {
        if (result?.error) throw new Error(result.error);
        return result?.value;
      }),
    /** Calls a command of Rust, as the interface does. */
    invoke: (command, args = {}) =>
      session.runAsync((name, input) => window.__TAURI_INTERNALS__.invoke(name, input), command, args),
    windows: () => request("GET", `${base}/window/handles`),
    switchTo: (handle) => request("POST", `${base}/window`, { handle }),
    find: async (css) => {
      const found = await request("POST", `${base}/element`, { using: "css selector", value: css });
      // Older drivers answer with the key of the JSON Wire protocol.
      return found?.[ELEMENT] ?? found?.ELEMENT ?? Object.values(found ?? {})[0];
    },
    click: (id) => request("POST", `${base}/element/${id}/click`, {}),
    type: (id, text) => request("POST", `${base}/element/${id}/value`, { text }),
    /** Sends keys to the element with the focus. */
    keys: async (...keys) => {
      const actions = keys.flatMap((key) => [
        { type: "keyDown", value: key },
        { type: "keyUp", value: key },
      ]);
      await request("POST", `${base}/actions`, { actions: [{ type: "key", id: "keyboard", actions }] });
    },
    screenshot: () => request("GET", `${base}/screenshot`),
    close: () => request("DELETE", base),
  };
  return session;
}

/** WebDriver codes of the keys used in the tests. */
export const Key = { Enter: "\uE007", Escape: "\uE00C", Delete: "\uE017", F2: "\uE032", Tab: "\uE004" };

/** Waits for a condition of the page, which runs as `session.run`. */
export async function waitFor(session, fn, { timeout = 10_000, label = String(fn), args = [] } = {}) {
  const start = Date.now();
  let last;
  while (Date.now() - start < timeout) {
    last = await session.run(fn, ...args);
    if (last) return last;
    await sleep(150);
  }
  throw new Error(`Timed out waiting for ${label} (last: ${JSON.stringify(last)})`);
}
