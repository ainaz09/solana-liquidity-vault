import { AnchorProvider, Program, type AnchorWallet, type Idl } from "@coral-xyz/anchor";
import type { Connection } from "@solana/web3.js";
import { PublicKey } from "@solana/web3.js";
import idl from "./idl/liquidity_vault.json";
import { ADMIN_PUBKEY, CLUSTER, PROGRAM_ID } from "./config";

// The IDL is produced by `anchor build`. Copy target/idl/liquidity_vault.json to src/idl/ first (see web/README.md).

const encode = (text: string) => new TextEncoder().encode(text);

/** Config PDA: seeds ["config", admin]. Every vault is found from the admin key. */
export function getConfigPda(): PublicKey {
  const [pda] = PublicKey.findProgramAddressSync([encode("config"), ADMIN_PUBKEY.toBuffer()], PROGRAM_ID);
  return pda;
}

/** UserPosition PDA: seeds ["position", config, user]. */
export function getPositionPda(config: PublicKey, user: PublicKey): PublicKey {
  const [pda] = PublicKey.findProgramAddressSync(
    [encode("position"), config.toBuffer(), user.toBuffer()],
    PROGRAM_ID,
  );
  return pda;
}

/** Link to the transaction on Solana Explorer, on devnet. */
export function explorerTxUrl(signature: string): string {
  return `https://explorer.solana.com/tx/${signature}?cluster=${CLUSTER}`;
}

/** Creates an Anchor Program client that signs with the connected wallet. */
export function getProgram(connection: Connection, wallet: AnchorWallet): Program<Idl> {
  const provider = new AnchorProvider(connection, wallet, { commitment: "confirmed" });
  return new Program(idl as Idl, provider);
}

/** Turns an unknown thrown value into readable text for the status line. */
export function errorText(err: unknown): string {
  return err instanceof Error ? err.message : String(err);
}

/** Converts a user-typed integer (in the token's smallest units) into a string. Returns null if invalid. */
export function parseBaseUnits(input: string): string | null {
  const trimmed = input.trim();
  if (!/^\d+$/.test(trimmed) || BigInt(trimmed) === 0n) return null;
  return trimmed;
}
