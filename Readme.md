samuelhorjet@SamuelHorjet:/mnt/c/Users/Samuel/Documents/my-dlmm-provider/perp$ anchor run test
yarn run v1.22.22
warning ../../../package.json: No license field
$ /mnt/c/Users/Samuel/Documents/my-dlmm-provider/perp/node_modules/.bin/ts-mocha -p ./tsconfig.json -t 1000000 'tests/**/*.ts'
bigint: Failed to load bindings, pure JS will be used (try npm run rebuild?)
(node:4069) [MODULE_TYPELESS_PACKAGE_JSON] Warning: Module type of file:///mnt/c/Users/Samuel/Documents/my-dlmm-provider/perp/tests/perp.ts is not specified and it doesn't parse as CommonJS.
Reparsing as ES module because module syntax was detected. This incurs a performance overhead.
To eliminate this warning, add "type": "module" to /mnt/c/Users/Samuel/Documents/my-dlmm-provider/perp/package.json.       
(Use `node --trace-warnings ...` to show where the warning was created)


  perp-dex on devnet with custom wallet
--- Devnet Test ---
Test Wallet Address: CV7S6cwGf3UDoNEpHMvHMr9egArgK9pkH7jM2FwnAqKz
Using unique market seed: D4ZTnGmBucdQa12Gjt6yQxkdgRcHT6MVWahgw647xFEe
Created Mock Price Feed Account: 5QN5GpZYgsoGNJUhrJotgmRMC243gfc9NacXXhDPVp5K
Creating new Mock USDC mint: uuVUjbrx4AAzFgwQdqX2siczvkCXbVcvppA2tv6HBM3
Creating user token account and minting initial tokens...
Setup complete.

    ✔ Initializes the market! (2480ms)
User profile may already exist.
    ✔ Creates a user profile! (539ms)
    ✔ Deposits collateral (3529ms)
    ✔ Opens a long position (5845ms)
    ✔ Closes the position (6730ms)
    ✔ Withdraws collateral (5502ms)


  6 passing (39s)

Done in 94.97s.

the test passed here, but to allow it to pass at your side, create this 2 wallet dev-wallet.json and fund it, dont bother creating the minting wallet, that will be created by itself but take note, you will keep deleting the mint wallet every single time to you want to test, if you dont, the teat will fail, it will show this "samuelhorjet@SamuelHorjet:/mnt/c/Users/Samuel/Documents/my-dlmm-provider/perp$ anchor run test
yarn run v1.22.22
warning ../../../package.json: No license field
$ /mnt/c/Users/Samuel/Documents/my-dlmm-provider/perp/node_modules/.bin/ts-mocha -p ./tsconfig.json -t 1000000 'tests/**/*.ts'
bigint: Failed to load bindings, pure JS will be used (try npm run rebuild?)
(node:4029) [MODULE_TYPELESS_PACKAGE_JSON] Warning: Module type of file:///mnt/c/Users/Samuel/Documents/my-dlmm-provider/perp/tests/perp.ts is not specified and it doesn't parse as CommonJS.
Reparsing as ES module because module syntax was detected. This incurs a performance overhead.
To eliminate this warning, add "type": "module" to /mnt/c/Users/Samuel/Documents/my-dlmm-provider/perp/package.json.       
(Use `node --trace-warnings ...` to show where the warning was created)


  perp-dex on devnet with custom wallet
--- Devnet Test ---
Test Wallet Address: CV7S6cwGf3UDoNEpHMvHMr9egArgK9pkH7jM2FwnAqKz
Using unique market seed: B6rviuchAkKpU7FQfHxgRyPVU4RX7KhMvrYE1eUDDiFg
Created Mock Price Feed Account: A1qZKjJNfWeN4n9yg3Vys6z8Vomdx85K2qDEkPDepwap
Creating new Mock USDC mint: 3N8NME7PRnh5mwqm6kDKD9g5JLAcG9ydpHT6KwH9pdj2
    1) "before all" hook for "Initializes the market!"


  0 passing (13s)
  1 failing

  1) perp-dex on devnet with custom wallet
       "before all" hook for "Initializes the market!":
     Error: Simulation failed.
Message: Transaction simulation failed: Error processing Instruction 0: custom program error: 0x0.
Logs:
[
  "Program 11111111111111111111111111111111 invoke [1]",
  "Create Account: account Address { address: 3N8NME7PRnh5mwqm6kDKD9g5JLAcG9ydpHT6KwH9pdj2, base: None } already in use",  
  "Program 11111111111111111111111111111111 failed: custom program error: 0x0"
].
Catch the `SendTransactionError` and call `getLogs()` on it for full details.
      at Connection.sendEncodedTransaction (node_modules/@solana/web3.js/src/connection.ts:6053:13)
      at processTicksAndRejections (node:internal/process/task_queues:105:5)
      at Connection.sendRawTransaction (node_modules/@solana/web3.js/src/connection.ts:6009:20)
      at Connection.sendTransaction (node_modules/@solana/web3.js/src/connection.ts:5997:12)
      at sendAndConfirmTransaction (node_modules/@solana/web3.js/src/utils/send-and-confirm-transaction.ts:36:21)



error Command failed with exit code 1.
info Visit https://yarnpkg.com/en/docs/cli/run for documentation about this command."