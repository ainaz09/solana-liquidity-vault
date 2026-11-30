import { useCallback, useEffect, useState } from "react";
import { BN } from "@coral-xyz/anchor";
import { useAnchorWallet, useConnection, useWallet } from "@solana/wallet-adapter-react";
import { ASSOCIATED_TOKEN_PROGRAM_ID, TOKEN_PROGRAM_ID, getAssociatedTokenAddressSync } from "@solana/spl-token";
import { PublicKey, SystemProgram } from "@solana/web3.js";
import { errorText, getConfigPda, getPositionPda, getProgram, parseBaseUnits } from "../solana";
import { TxLinks } from "./TxLinks";

/** Fields of the Config account that this page reads (names follow the IDL, camelCase). */
interface VaultConfig {
  admin: PublicKey;
  depositMint: PublicKey;
  shareMint: PublicKey;
  vaultToken: PublicKey;
  totalShares: BN;
}

/** Fields of the UserPosition account that this page reads. */
interface UserPosition {
  shares: BN;
}

/** User-facing page: shows balances and runs deposit and withdraw. */
export function VaultPage() {
  const { connection } = useConnection();
  const { publicKey } = useWallet();
  const wallet = useAnchorWallet();

  const [config, setConfig] = useState<VaultConfig | null>(null);
  const [vaultAssets, setVaultAssets] = useState("-");
  const [position, setPosition] = useState<UserPosition | null>(null);
  const [depositAmount, setDepositAmount] = useState("");
  const [withdrawShares, setWithdrawShares] = useState("");
  const [signatures, setSignatures] = useState<string[]>([]);
  const [status, setStatus] = useState("");
  const [busy, setBusy] = useState(false);

  /** Reads the Config, the vault token balance and the user's UserPosition from devnet. */
  const loadVault = useCallback(async () => {
    if (!wallet) return;
    try {
      const program = getProgram(connection, wallet);
      const configPda = getConfigPda();
      const cfg = (await program.account.config.fetch(configPda)) as unknown as VaultConfig;
      setConfig(cfg);

      // Tokens held by the vault, in smallest units (same unit as the deposit inputs).
      const balance = await connection.getTokenAccountBalance(cfg.vaultToken);
      setVaultAssets(balance.value.amount);

      const positionPda = getPositionPda(configPda, wallet.publicKey);
      const pos = (await program.account.userPosition.fetchNullable(positionPda)) as unknown as UserPosition | null;
      setPosition(pos);
    } catch (err) {
      setConfig(null);
      setStatus(`Could not load the vault. Check PROGRAM_ID and ADMIN_PUBKEY in src/config.ts. (${errorText(err)})`);
    }
  }, [connection, wallet]);

  useEffect(() => {
    loadVault();
  }, [loadVault]);

  /** Runs one transaction, records its signature, then reloads the balances. */
  async function sendTx(action: () => Promise<string>) {
    setBusy(true);
    setStatus("");
    try {
      const sig = await action();
      setSignatures((prev) => [sig, ...prev]);
      setStatus("Transaction confirmed.");
      await loadVault();
    } catch (err) {
      setStatus(`Transaction failed: ${errorText(err)}`);
    } finally {
      setBusy(false);
    }
  }

  async function onDeposit() {
    if (!wallet || !config) return;
    const amount = parseBaseUnits(depositAmount);
    if (!amount) {
      setStatus("Enter a whole number greater than 0 (smallest token units).");
      return;
    }

    await sendTx(async () => {
      const program = getProgram(connection, wallet);
      const user = wallet.publicKey;
      const configPda = getConfigPda();
      const positionPda = getPositionPda(configPda, user);

      // The user's card must exist before the first deposit. Create it if it is missing.
      if (!position) {
        const openSig = await program.methods
          .openPosition()
          .accounts({ user, config: configPda, position: positionPda, systemProgram: SystemProgram.programId })
          .rpc();
        setSignatures((prev) => [openSig, ...prev]);
      }

      return program.methods
        .deposit(new BN(amount))
        .accounts({
          user,
          config: configPda,
          shareMint: config.shareMint,
          vaultToken: config.vaultToken,
          userDepositToken: getAssociatedTokenAddressSync(config.depositMint, user),
          userShareToken: getAssociatedTokenAddressSync(config.shareMint, user),
          position: positionPda,
          tokenProgram: TOKEN_PROGRAM_ID,
          associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
          systemProgram: SystemProgram.programId,
        })
        .rpc();
    });
  }

  async function onWithdraw() {
    if (!wallet || !config) return;
    const shares = parseBaseUnits(withdrawShares);
    if (!shares) {
      setStatus("Enter a whole number greater than 0 (share units).");
      return;
    }
    // Quick client-side check. The program enforces the same rule on-chain.
    if (!position || new BN(shares).gt(position.shares)) {
      setStatus("You do not have that many shares.");
      return;
    }

    await sendTx(async () => {
      const program = getProgram(connection, wallet);
      const user = wallet.publicKey;
      const configPda = getConfigPda();

      return program.methods
        .withdraw(new BN(shares))
        .accounts({
          user,
          config: configPda,
          shareMint: config.shareMint,
          vaultToken: config.vaultToken,
          userDepositToken: getAssociatedTokenAddressSync(config.depositMint, user),
          userShareToken: getAssociatedTokenAddressSync(config.shareMint, user),
          position: getPositionPda(configPda, user),
          tokenProgram: TOKEN_PROGRAM_ID,
        })
        .rpc();
    });
  }

  if (!publicKey) {
    return <p>Connect a wallet (Phantom or Solflare, on devnet) to see your share balance.</p>;
  }

  return (
    <section>
      <h2>Vault</h2>
      {config ? (
        <ul>
          <li>Total shares: {config.totalShares.toString()}</li>
          <li>Tokens in vault (smallest units): {vaultAssets}</li>
        </ul>
      ) : (
        <p>Loading vault...</p>
      )}

      <h2>Your position</h2>
      <p>
        Your shares: <strong>{position ? position.shares.toString() : "0"}</strong>
        {!position && " (no position yet; your first deposit creates it)"}
      </p>

      <h3>Deposit</h3>
      <input
        type="text"
        inputMode="numeric"
        placeholder="amount (smallest units)"
        value={depositAmount}
        onChange={(e) => setDepositAmount(e.target.value)}
        disabled={busy || !config}
      />{" "}
      <button onClick={onDeposit} disabled={busy || !config}>
        Deposit
      </button>

      <h3>Withdraw</h3>
      <input
        type="text"
        inputMode="numeric"
        placeholder="shares to burn"
        value={withdrawShares}
        onChange={(e) => setWithdrawShares(e.target.value)}
        disabled={busy || !config}
      />{" "}
      <button onClick={onWithdraw} disabled={busy || !config}>
        Withdraw
      </button>

      <p>
        <button onClick={loadVault} disabled={busy}>
          Refresh
        </button>
      </p>

      {status && <p>{status}</p>}
      <TxLinks signatures={signatures} />
    </section>
  );
}
