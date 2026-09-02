// capture-wamp.mjs — log the 3DxWare WAMP WebSocket frames Onshape exchanges with the
// real driver, over the Chrome DevTools Protocol. No reboot, no proxy, no browser patch.
//
// Prereqs:
//   1. Launch a dedicated Chrome with a throwaway profile and the debug port:
//        chrome.exe --remote-debugging-port=9222 --user-data-dir=%TEMP%\onshape-cdp
//   2. Sign into Onshape in that window and open a Part Studio (the puck should already move
//      the model — that is the real 3DxService driving it).
//   3.  npm i chrome-remote-interface
//       node capture-wamp.mjs [outfile.jsonl]
//
// Output: one JSON object per line — { t, dir, url, opcode, payload } where
//   dir = "recv" (driver -> browser: self:read / self:update, incl. view.affine)
//       | "sent" (browser -> driver: replies, focus, create/subscribe)
// Filtered to the 3Dconnexion loopback socket only. Ctrl+C to stop.

import CDP from "chrome-remote-interface";
import { appendFileSync } from "node:fs";

const OUT = process.argv[2] ?? "captures/wamp-frames.jsonl";
const isPuckSocket = (url) =>
  url.includes("3dconnexion") || url.includes("127.51.68.120");

const client = await CDP({ port: 9222 }).catch((e) => {
  console.error(
    "Could not attach to Chrome on :9222. Launch it with " +
      "--remote-debugging-port=9222 first.\n",
    e.message,
  );
  process.exit(1);
});

const { Network } = client;
await Network.enable();

// requestId -> url, so frame events (which only carry requestId) can be filtered.
const sockets = new Map();
Network.webSocketCreated(({ requestId, url }) => {
  sockets.set(requestId, url);
  if (isPuckSocket(url)) console.error("[ws] opened", url);
});
Network.webSocketClosed(({ requestId }) => sockets.delete(requestId));

const record = (dir) => ({ requestId, timestamp, response }) => {
  const url = sockets.get(requestId) ?? "";
  if (!isPuckSocket(url)) return;
  appendFileSync(
    OUT,
    JSON.stringify({
      t: timestamp,
      dir,
      url,
      opcode: response.opcode,
      payload: response.payloadData,
    }) + "\n",
  );
};

Network.webSocketFrameReceived(record("recv"));
Network.webSocketFrameSent(record("sent"));

console.error(`capturing 3Dconnexion WAMP frames to ${OUT} — Ctrl+C to stop`);
process.on("SIGINT", async () => {
  await client.close();
  process.exit(0);
});
