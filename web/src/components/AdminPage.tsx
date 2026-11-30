import { useState } from "react";
import { useAnchorWallet, useConnection, useWallet } from "@solana/wallet-adapter-react";
import { ADMIN_PUBKEY } from "../config";
import { clmmClosePosition, clmmCollectFees, clmmSwap, parseAccountList } from "../clmm";
import { errorText, getProgram } from "../solana";
import { TxLinks } from "./TxLinks";

/**
 * Admin page: CLMM swap, collect fees and close position. Only the admin wallet can use it.
 * Paste the Raydium accounts in the order listed in docs/week11-raydium-clmm-notes.md.
 */
export function AdminPage() {
  const { publicKey } = useWallet();
  const anchorWallet = useAnchorWallet();
  const { connection } = useConnection();
  const isAdmin = !!publicKey && publicKey.equals(ADMIN_PUBKEY);

  const [swapAmount, setSwapAmount] = useState("");
  const [swapThreshold, setSwapThreshold] = useState("");
  const [swapPriceLimit, setSwapPriceLimit] = useState("0");
  const [swapIsBaseInput, setSwapIsBaseInput] = useState(true);
  const [swapAccounts, setSwapAccounts] = useState("");

  const [fee0Min, setFee0Min] = useState("0");
  const [fee1Min, setFee1Min] = useState("0");
  const [collectAccounts, setCollectAccounts] = useState("");
  const [closeAccounts, setCloseAccounts] = useState("");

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

  if (!publicKey || !anchorWallet) {
    return <p>Connect the admin wallet to use this page.</p>;
  }
  if (!isAdmin) {
    return <p>This wallet is not the vault admin. Set ADMIN_PUBKEY in src/config.ts if this is wrong.</p>;
  }

  /** Builds the Anchor client for the connected admin wallet. */
  const program = () => getProgram(connection, anchorWallet);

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
      <p>
        <textarea
          rows={3}
          cols={70}
          placeholder="13 swap accounts in order, then tick arrays (comma or space separated)"
          value={swapAccounts}
          onChange={(e) => setSwapAccounts(e.target.value)}
        />
      </p>
      <button
        disabled={busy}
        onClick={() =>
          run(() =>
            clmmSwap(
              program(),
              publicKey,
              {
                amount: swapAmount,
                otherAmountThreshold: swapThreshold,
                sqrtPriceLimitX64: swapPriceLimit,
                isBaseInput: swapIsBaseInput,
              },
              parseAccountList(swapAccounts),
            ),
          )
        }
      >
        Swap
      </button>

      <h3>Collect fees</h3>
      <p>
        <input placeholder="min amount 0" value={fee0Min} onChange={(e) => setFee0Min(e.target.value)} />{" "}
        <input placeholder="min amount 1" value={fee1Min} onChange={(e) => setFee1Min(e.target.value)} />
      </p>
      <p>
        <textarea
          rows={3}
          cols={70}
          placeholder="16 decrease accounts in order, then reward accounts"
          value={collectAccounts}
          onChange={(e) => setCollectAccounts(e.target.value)}
        />
      </p>
      <button
        disabled={busy}
        onClick={() =>
          run(() => clmmCollectFees(program(), publicKey, fee0Min, fee1Min, parseAccountList(collectAccounts)))
        }
      >
        Collect fees
      </button>

      <h3>Close position</h3>
      <p>
        <textarea
          rows={3}
          cols={70}
          placeholder="6 close accounts in order"
          value={closeAccounts}
          onChange={(e) => setCloseAccounts(e.target.value)}
        />
      </p>
      <button
        disabled={busy}
        onClick={() => run(() => clmmClosePosition(program(), publicKey, parseAccountList(closeAccounts)))}
      >
        Close position
      </button>

      {status && <p>{status}</p>}
      <TxLinks signatures={signatures} />
    </section>
  );
}
