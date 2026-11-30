import { explorerTxUrl } from "../solana";

/** Shows each transaction signature as a link to Solana Explorer (devnet). */
export function TxLinks({ signatures }: { signatures: string[] }) {
  if (signatures.length === 0) return null;

  return (
    <div>
      <h4>Transactions</h4>
      <ul>
        {signatures.map((sig) => (
          <li key={sig}>
            <a href={explorerTxUrl(sig)} target="_blank" rel="noreferrer">
              {sig.slice(0, 8)}...{sig.slice(-8)}
            </a>
          </li>
        ))}
      </ul>
    </div>
  );
}
