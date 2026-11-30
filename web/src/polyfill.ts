// Anchor and @solana/web3.js expect a Node-style Buffer global in the browser.
// This file must be the first import in main.tsx so the global exists before anything else loads.
import { Buffer } from "buffer";

(globalThis as unknown as { Buffer: typeof Buffer }).Buffer = Buffer;
