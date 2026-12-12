// Minimal stdio MCP server for tests (`AGT.OBJ.110.404.DSK`, #142). Newline-delimited JSON-RPC
// on stdin and stdout. It offers one tool, `echo`, which returns its `text` argument.
const readline = require("readline");

const send = (message) => process.stdout.write(JSON.stringify(message) + "\n");
const TOOLS = [
  {
    name: "echo",
    description: "Echo back the text argument",
    inputSchema: {
      type: "object",
      properties: { text: { type: "string" } },
      required: ["text"],
    },
  },
];

readline.createInterface({ input: process.stdin }).on("line", (line) => {
  let message;
  try {
    message = JSON.parse(line);
  } catch {
    return;
  }
  if (message.id === undefined) return; // notifications get no reply
  const { id, method, params } = message;
  switch (method) {
    case "initialize":
      send({
        jsonrpc: "2.0",
        id,
        result: {
          protocolVersion: params?.protocolVersion ?? "2025-06-18",
          capabilities: { tools: {} },
          serverInfo: { name: "fake-outside", version: "0.0.1" },
        },
      });
      break;
    case "tools/list":
      send({ jsonrpc: "2.0", id, result: { tools: TOOLS } });
      break;
    case "tools/call":
      send({
        jsonrpc: "2.0",
        id,
        result: {
          content: [{ type: "text", text: "echo: " + (params?.arguments?.text ?? "") }],
          isError: false,
        },
      });
      break;
    default:
      send({ jsonrpc: "2.0", id, error: { code: -32601, message: "method not found" } });
  }
});
