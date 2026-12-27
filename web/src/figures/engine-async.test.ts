import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { createEngineLoader } from "./engine";

const WASM = new Uint8Array(readFileSync(join(import.meta.dir, "../../wasm/pkg/engine.wasm")));

function deferred() {
  let resolve!: () => void;
  const promise = new Promise<void>((r) => {
    resolve = r;
  });
  return { promise, resolve };
}

async function withServer(
  handler: (request: Request) => Response | Promise<Response>,
  run: (url: string) => Promise<void>,
) {
  const server = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch: handler });
  try {
    await run(new URL("/engine.wasm", server.url).href);
  } finally {
    server.stop(true);
  }
}

test("engine loader retries after transient HTTP 503 with a single fetch per attempt", async () => {
  let requests = 0;
  await withServer(
    () => {
      requests++;
      if (requests === 1) {
        return new Response("Service Unavailable", {
          status: 503,
          headers: { "content-type": "text/html" },
        });
      }
      return new Response(WASM, {
        status: 200,
        headers: { "content-type": "application/wasm" },
      });
    },
    async (url) => {
      const load = createEngineLoader(() => url);
      await expect(load()).rejects.toThrow("Failed to fetch engine (503)");
      expect(requests).toBe(1);

      const eng = await load();
      expect(requests).toBe(2);
      const answer = eng.smiles("CCO");
      expect(answer.status).toBe(0);
      expect((answer.json as { formula?: string }).formula).toBe("H6C2O");
    },
  );
});

test("engine loader shares one in-flight HTTP request across concurrent callers and caches the result", async () => {
  let requests = 0;
  const requested = deferred();
  const release = deferred();

  await withServer(
    async () => {
      requests++;
      requested.resolve();
      await release.promise;
      return new Response(WASM, {
        status: 200,
        headers: { "content-type": "application/wasm" },
      });
    },
    async (url) => {
      const load = createEngineLoader(() => url);
      const first = load();
      const second = load();
      await requested.promise;
      const third = load();
      release.resolve();

      const [a, b, c] = await Promise.all([first, second, third]);
      expect(a).toBe(b);
      expect(b).toBe(c);
      expect(requests).toBe(1);
      expect(await load()).toBe(a);
      expect(requests).toBe(1);
      expect((a.smiles("CCO").json as { formula?: string }).formula).toBe("H6C2O");
    },
  );
});

test("engine loader falls back to arrayBuffer on wrong MIME type without a second HTTP fetch", async () => {
  let requests = 0;
  await withServer(
    () => {
      requests++;
      return new Response(WASM, {
        status: 200,
        headers: { "content-type": "text/plain" },
      });
    },
    async (url) => {
      const load = createEngineLoader(() => url);
      const eng = await load();
      expect(requests).toBe(1);
      expect((eng.smiles("CCO").json as { formula?: string }).formula).toBe("H6C2O");
    },
  );
});
