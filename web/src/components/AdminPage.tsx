import { useState } from "react";
import { useWallet } from "@solana/wallet-adapter-react";
import { ADMIN_PUBKEY } from "../config";
import { clmmClosePosition, clmmCollectFees, clmmSwap } from "../clmm";
import { errorText } from "../solana";
import { TxLinks } from "./TxLinks";

/** Admin page: CLMM swap, collect fees and close position. Only the admin wallet can use it. */
export function AdminPage() {
  const { publicKey } = useWallet();
  const isAdmin = !!publicKey && publicKey.equals(ADMIN_PUBKEY);

  const [swapAmount, setSwapAmount] = useState("");
  const [swapThreshold, setSwapThreshold] = useState("");
  const [swapPriceLimit, setSwapPriceLimit] = useState("0");
  const [swapIsBaseInput, setSwapIsBaseInput] = useState(true);
  const [positionMint, setPositionMint] = useState("");

  const [signatures, setSignatures] = useState<string[]>([]);
  const [status, setStatus] = useState("");
  const [busy, setBusy] = useState(false);

  /** Runs one admin action, records its signature, and shows errors on the page. */
  async function run(action: () => Promise<string>) {
    setBusy(true);
    setStatus("");
    try {
      const sig = await action();
      setSignatures((prev) => [sig, ...prev]);
      setStatus("Transaction confirmed.");
    } catch (err) {
      setStatus(`Failed: ${errorText(err)}`);
    } finally {
      setBusy(false);
    }
  }

  if (!publicKey) {
    return <p>Connect the admin wallet to use this page.</p>;
  }
  if (!isAdmin) {
    return <p>This wallet is not the vault admin. Set ADMIN_PUBKEY in src/config.ts if this is wrong.</p>;
  }

  return (
    <section>
      <h2>Admin: CLMM</h2>

      <h3>Swap</h3>
      <p>
        <input placeholder="amount" value={swapAmount} onChange={(e) => setSwapAmount(e.target.value)} />{" "}
        <input
          placeholder="minimum out (other_amount_threshold)"
          value={swapThreshold}
          onChange={(e) => setSwapThreshold(e.target.value)}
        />{" "}
        <input
          placeholder="sqrt price limit (x64)"
          value={swapPriceLimit}
          onChange={(e) => setSwapPriceLimit(e.target.value)}
        />{" "}
        <label>
          <input type="checkbox" checked={swapIsBaseInput} onChange={(e) => setSwapIsBaseInput(e.target.checked)} />
          amount is input
        </label>
      </p>
      <button
        disabled={busy}
        onClick={() =>
          run(() =>
            clmmSwap({
              amount: swapAmount,
              otherAmountThreshold: swapThreshold,
              sqrtPriceLimitX64: swapPriceLimit,
              isBaseInput: swapIsBaseInput,
            }),
          )
        }
      >
        Swap
      </button>

      <h3>Position</h3>
      <p>
        <input
          placeholder="position NFT mint"
          value={positionMint}
          onChange={(e) => setPositionMint(e.target.value)}
        />
      </p>
      <button disabled={busy || !positionMint} onClick={() => run(() => clmmCollectFees(positionMint))}>
        Collect fees
      </button>{" "}
      <button disabled={busy || !positionMint} onClick={() => run(() => clmmClosePosition(positionMint))}>
        Close position
      </button>

      {status && <p>{status}</p>}
      <TxLinks signatures={signatures} />
    </section>
  );
}
