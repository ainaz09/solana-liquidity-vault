import { useState } from "react";
import { WalletMultiButton } from "@solana/wallet-adapter-react-ui";
import { VaultPage } from "./components/VaultPage";
import { AdminPage } from "./components/AdminPage";

type Tab = "vault" | "admin";

export function App() {
  const [tab, setTab] = useState<Tab>("vault");

  return (
    <div style={{ maxWidth: 720, margin: "0 auto", padding: 16, fontFamily: "system-ui, sans-serif" }}>
      <header style={{ display: "flex", justifyContent: "space-between", alignItems: "center" }}>
        <h1>Liquidity Vault (devnet)</h1>
        <WalletMultiButton />
      </header>

      <nav style={{ display: "flex", gap: 8, marginBottom: 16 }}>
        <button onClick={() => setTab("vault")} disabled={tab === "vault"}>
          Vault
        </button>
        <button onClick={() => setTab("admin")} disabled={tab === "admin"}>
          Admin
        </button>
      </nav>

      {tab === "vault" ? <VaultPage /> : <AdminPage />}
    </div>
  );
}
