// Admin-only CLMM calls. Each function returns the transaction signature.
//
// STATUS: the program does not have these instructions yet. programs/liquidity_vault/src/lib.rs
// contains only initialize_vault, open_position, deposit and withdraw. These stubs throw until
// the instructions are added to the program, the IDL is regenerated and the calls below are written.
//
// When they exist, build each call like the deposit call in components/VaultPage.tsx:
//   program.methods.clmmSwap(...).accounts({...}).rpc()
// The account lists come from docs/week11-raydium-clmm-notes.md (sections 2, 4 and 5).
// Check the devnet program id and the pool accounts there before using them.

const NOT_READY = "is not in the program yet (see web/src/clmm.ts)";

export interface SwapArgs {
  amount: string;
  otherAmountThreshold: string;
  sqrtPriceLimitX64: string;
  isBaseInput: boolean;
}

export async function clmmSwap(_args: SwapArgs): Promise<string> {
  throw new Error(`clmm_swap ${NOT_READY}`);
}

export async function clmmCollectFees(_positionNftMint: string): Promise<string> {
  throw new Error(`clmm_collect_fees ${NOT_READY}`);
}

export async function clmmClosePosition(_positionNftMint: string): Promise<string> {
  throw new Error(`clmm_close_position ${NOT_READY}`);
}
