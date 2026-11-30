// Admin-only CLMM calls. Each function returns the transaction signature.
//
// The program checks that the signer is the vault admin (has_one = admin) and fixes the flags for
// each Raydium account itself (raydium.rs). The client only passes the Raydium accounts, in the
// order listed in docs/week11-raydium-clmm-notes.md (section 2 swap, 4 collect, 5 close).
//
// UNVERIFIED: the devnet CLMM program id below. Two sources disagree (notes item 1).
// Check it on devnet before use.

import { BN, type Idl, type Program } from "@coral-xyz/anchor";
import { PublicKey, type AccountMeta } from "@solana/web3.js";
import { getConfigPda } from "./solana";

export const RAYDIUM_CLMM_PROGRAM_ID = new PublicKey("DRayAUgENGQBKVaX8owNhgzkEDyoHTGVEGHVJT1E9pfH");

export interface SwapArgs {
  amount: string;
  otherAmountThreshold: string;
  sqrtPriceLimitX64: string;
  isBaseInput: boolean;
}

/** Remaining accounts for the program. Flags are set by the program, so the client marks all as writable. */
function remaining(accounts: PublicKey[]): AccountMeta[] {
  return accounts.map((pubkey) => ({ pubkey, isSigner: false, isWritable: true }));
}

/** Swap through Raydium. `accounts` = the 13 swap_v2 accounts in order, then tick arrays. */
export async function clmmSwap(
  program: Program<Idl>,
  admin: PublicKey,
  args: SwapArgs,
  accounts: PublicKey[],
): Promise<string> {
  return program.methods
    .clmmSwap(
      new BN(args.amount),
      new BN(args.otherAmountThreshold),
      new BN(args.sqrtPriceLimitX64),
      args.isBaseInput,
    )
    .accounts({ admin, config: getConfigPda(), raydiumClmm: RAYDIUM_CLMM_PROGRAM_ID })
    .remainingAccounts(remaining(accounts))
    .rpc();
}

/** Collect fees (decrease liquidity by 0). `accounts` = the 16 decrease accounts in order, then reward accounts. */
export async function clmmCollectFees(
  program: Program<Idl>,
  admin: PublicKey,
  amount0Min: string,
  amount1Min: string,
  accounts: PublicKey[],
): Promise<string> {
  return program.methods
    .clmmCollectFees(new BN(amount0Min), new BN(amount1Min))
    .accounts({ admin, config: getConfigPda(), raydiumClmm: RAYDIUM_CLMM_PROGRAM_ID })
    .remainingAccounts(remaining(accounts))
    .rpc();
}

/** Close the position. `accounts` = the 6 close accounts in order. Collect fees first. */
export async function clmmClosePosition(
  program: Program<Idl>,
  admin: PublicKey,
  accounts: PublicKey[],
): Promise<string> {
  return program.methods
    .clmmClosePosition()
    .accounts({ admin, config: getConfigPda(), raydiumClmm: RAYDIUM_CLMM_PROGRAM_ID })
    .remainingAccounts(remaining(accounts))
    .rpc();
}

/** Parses a comma- or newline-separated list of public keys. Throws with the bad entry if one is invalid. */
export function parseAccountList(text: string): PublicKey[] {
  return text
    .split(/[\s,]+/)
    .map((s) => s.trim())
    .filter(Boolean)
    .map((s) => {
      try {
        return new PublicKey(s);
      } catch {
        throw new Error(`not a public key: ${s}`);
      }
    });
}
