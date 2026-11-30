import { PublicKey } from "@solana/web3.js";

/*
 * TODO: these two values are placeholders.
 * Replace them after `anchor deploy --provider.cluster devnet`:
 *   - PROGRAM_ID: the program id printed by `anchor keys list` (or in Anchor.toml after `anchor keys sync`).
 *   - ADMIN_PUBKEY: the wallet that ran `initialize_vault`. The Config PDA is derived from it,
 *     so the vault cannot be found without it.
 * Only public keys belong here. Never put a private key or seed phrase in this file.
 */
export const PROGRAM_ID = new PublicKey("Stake11111111111111111111111111111111111111"); // TODO: set after anchor deploy
export const ADMIN_PUBKEY = new PublicKey("11111111111111111111111111111111"); // TODO: set after anchor deploy

export const CLUSTER = "devnet" as const;
export const RPC_URL = "https://api.devnet.solana.com";
