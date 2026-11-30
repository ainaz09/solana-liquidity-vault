# Liquidity Vault web app (week 14)

A minimal React + TypeScript + Vite front end for the `liquidity_vault` program on devnet.

- **Vault tab**: connect Phantom or Solflare, see your share balance and the vault's total shares, deposit and withdraw.
- **Admin tab**: CLMM swap, collect fees and close position. Only the admin wallet can use it.
- Every transaction shows its signature with a link to Solana Explorer (devnet).

## Before you run it

1. Build the program and copy the IDL. The app imports `src/idl/liquidity_vault.json`, which `anchor build` creates:

   ```bash
   cd ..                      # the project root
   anchor build
   mkdir -p web/src/idl
   cp target/idl/liquidity_vault.json web/src/idl/
   ```

   The build fails until this file exists.

2. Deploy and set the ids. Edit `src/config.ts`:
   - `PROGRAM_ID`: the id from `anchor keys list`.
   - `ADMIN_PUBKEY`: the public key of the wallet that ran `initialize_vault`.

   The values in the file are placeholders marked `TODO`. Only public keys go in this file. Never add a private key or seed phrase.

3. In the wallet extension, switch to **Devnet** and fund the wallet with devnet SOL and the test deposit token.

## Install and run

```bash
cd web
npm install
npm run dev        # opens a local dev server (Vite prints the URL, usually http://localhost:5173)
```

Other scripts:

```bash
npm run build      # type-check, then build to dist/
npm run preview    # serve the built dist/
```

## Notes

- Amount inputs take whole numbers in the token's smallest units (base units), not decimals.
- The first deposit also creates your position account (`UserPosition`). The app does this automatically.
- The Admin tab's CLMM calls are stubs in `src/clmm.ts`. The program does not have the `clmm_*` instructions yet, so these calls throw a clear error until they are added and the IDL is regenerated.
- `src/polyfill.ts` and `vite.config.ts` contain a `Buffer` polyfill and `define` settings. Solana libraries need them in the browser.
