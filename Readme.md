````markdown
## 🧪 Running Tests

To run the tests:

```bash
anchor run test
````

Example output:

```
samuelhorjet@SamuelHorjet:/mnt/c/Users/Samuel/Documents/my-dlmm-provider/perp$ anchor run test
yarn run v1.22.22
warning ../../../package.json: No license field
$ /mnt/c/Users/Samuel/Documents/my-dlmm-provider/perp/node_modules/.bin/ts-mocha -p ./tsconfig.json -t 1000000 'tests/**/*.ts'
bigint: Failed to load bindings, pure JS will be used (try npm run rebuild?)
(node:4069) [MODULE_TYPELESS_PACKAGE_JSON] Warning: Module type of file:///mnt/c/Users/Samuel/Documents/my-dlmm-provider/perp/tests/perp.ts is not specified and it doesn't parse as CommonJS.
Reparsing as ES module because module syntax was detected. This incurs a performance overhead.
To eliminate this warning, add "type": "module" to /mnt/c/Users/Samuel/Documents/my-dlmm-provider/perp/package.json.

--- Devnet Test ---
Test Wallet Address: CV7S6cwGf3UDoNEpHMvHMr9egArgK9pkH7jM2FwnAqKz
Using unique market seed: D4ZTnGmBucdQa12Gjt6yQxkdgRcHT6MVWahgw647xFEe
Created Mock Price Feed Account: 5QN5GpZYgsoGNJUhrJotgmRMC243gfc9NacXXhDPVp5K
Creating new Mock USDC mint: uuVUjbrx4AAzFgwQdqX2siczvkCXbVcvppA2tv6HBM3
Creating user token account and minting initial tokens...
Setup complete.

✔ Initializes the market! (2480ms)
✔ Creates a user profile! (539ms)
✔ Deposits collateral (3529ms)
✔ Opens a long position (5845ms)
✔ Closes the position (6730ms)
✔ Withdraws collateral (5502ms)

6 passing (39s)

Done in 94.97s.
```

---

### ⚠️ Notes

* To make this test pass locally:

  1. Create a wallet file named **`dev-wallet.json`**.
  2. Fund it with SOL (e.g. `solana airdrop 2` on devnet).
  3. You **don’t need to manually create the minting wallet** — it will be created automatically.

* However, you **must delete the mint wallet each time** before re-running tests.
  Otherwise, you’ll get this error:

```
Error: Simulation failed.
Message: Transaction simulation failed: Error processing Instruction 0: custom program error: 0x0.
Logs:
[
  "Program 11111111111111111111111111111111 invoke [1]",
  "Create Account: account Address { address: 3N8NME7PRnh5mwqm6kDKD9g5JLAcG9ydpHT6KwH9pdj2, base: None } already in use",
  "Program 11111111111111111111111111111111 failed: custom program error: 0x0"
].
Catch the `SendTransactionError` and call `getLogs()` on it for full details.
```

---

✅ **Summary**

* Create and fund `dev-wallet.json`
* Delete mint wallet before every test run
* Run `anchor run test`
* Expect 6 passing tests if setup is correct
