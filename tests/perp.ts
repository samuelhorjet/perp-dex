import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { PerpDex } from "../target/types/perp_dex";
import { Keypair, PublicKey, SystemProgram, Connection } from "@solana/web3.js";
import {
  createMint,
  mintTo,
  TOKEN_PROGRAM_ID,
  getAccount,
  getAssociatedTokenAddressSync,
  createAssociatedTokenAccountInstruction,
} from "@solana/spl-token";
import { assert } from "chai";
import * as fs from "fs";
import os from "os";

// Function to load the Keypair from a JSON file
const loadWallet = (path: string): Keypair => {
  const fullPath = path.startsWith("~")
    ? path.replace("~", os.homedir())
    : path;
  if (!fs.existsSync(fullPath))
    throw new Error(`Wallet file not found at path: ${fullPath}`);
  const secretKey = JSON.parse(fs.readFileSync(fullPath, "utf-8"));
  return Keypair.fromSecretKey(new Uint8Array(secretKey));
};

// HELPER: Creates and initializes a mock price feed account
const createMockPriceFeedAccount = async (
  program: Program<PerpDex>,
  payer: Keypair,
  initialPrice: bigint,
  exponent: number = -6
): Promise<Keypair> => {
  const priceFeedAccount = Keypair.generate();
  const pythDataSize = 3312;

  const lamports =
    await program.provider.connection.getMinimumBalanceForRentExemption(
      pythDataSize
    );

  const createTx = new anchor.web3.Transaction().add(
    SystemProgram.createAccount({
      fromPubkey: payer.publicKey,
      newAccountPubkey: priceFeedAccount.publicKey,
      space: pythDataSize,
      lamports,
      programId: program.programId,
    })
  );
  await program.provider.sendAndConfirm(createTx, [payer, priceFeedAccount]);

  await program.methods
    .setMockPrice(new anchor.BN(initialPrice.toString()), exponent)
    .accounts({
      priceFeed: priceFeedAccount.publicKey,
    })
    .rpc();

  return priceFeedAccount;
};

describe("perp-dex on devnet with custom wallet", () => {
  const connection = new Connection(
    anchor.AnchorProvider.env().connection.rpcEndpoint,
    "confirmed"
  );
  const testWallet = loadWallet("./dev-wallet.json");
  const provider = new anchor.AnchorProvider(
    connection,
    new anchor.Wallet(testWallet),
    { commitment: "confirmed" }
  );
  anchor.setProvider(provider);

  const program = anchor.workspace.PerpDex as Program<PerpDex>;
  const adminAndUser = provider.wallet as anchor.Wallet;

  const marketSeed = anchor.web3.Keypair.generate();

  let collateralMint: PublicKey;
  let userCollateralAccount: PublicKey;
  let mockPriceFeed: Keypair;
  let priceFeed: PublicKey;

  const market = PublicKey.findProgramAddressSync(
    [Buffer.from("market"), marketSeed.publicKey.toBuffer()],
    program.programId
  )[0];
  const collateralVault = PublicKey.findProgramAddressSync(
    [Buffer.from("collateral_vault"), marketSeed.publicKey.toBuffer()],
    program.programId
  )[0];
  const userProfile = PublicKey.findProgramAddressSync(
    [Buffer.from("user_profile"), adminAndUser.publicKey.toBuffer()],
    program.programId
  )[0];

  const maxLeverage = 10;
  const depositAmount = new anchor.BN(100 * 1e6);
  const positionSize = new anchor.BN(500);
  const leverage = 5;

  let collateralMintKP: Keypair;
  const mintKeypairPath = "./mint-keypair.json";
  if (fs.existsSync(mintKeypairPath)) {
    collateralMintKP = loadWallet(mintKeypairPath);
  } else {
    collateralMintKP = Keypair.generate();
    fs.writeFileSync(
      mintKeypairPath,
      JSON.stringify(Array.from(collateralMintKP.secretKey))
    );
  }
  collateralMint = collateralMintKP.publicKey;

  before(async () => {
    console.log("--- Devnet Test ---");
    console.log("Test Wallet Address:", adminAndUser.publicKey.toBase58());
    console.log("Using unique market seed:", marketSeed.publicKey.toBase58());

    mockPriceFeed = await createMockPriceFeedAccount(
      program,
      testWallet,
      BigInt(50 * 1e6)
    );
    priceFeed = mockPriceFeed.publicKey;
    console.log("Created Mock Price Feed Account:", priceFeed.toBase58());

    try {
      await getAccount(provider.connection, collateralMint);
    } catch {
      console.log("Creating new Mock USDC mint:", collateralMint.toBase58());
      await createMint(
        provider.connection,
        testWallet,
        adminAndUser.publicKey,
        null,
        6,
        collateralMintKP
      );
    }

    userCollateralAccount = getAssociatedTokenAddressSync(
      collateralMint,
      adminAndUser.publicKey
    );

    try {
      await getAccount(provider.connection, userCollateralAccount);
    } catch {
      console.log("Creating user token account and minting initial tokens...");
      const tx = new anchor.web3.Transaction().add(
        createAssociatedTokenAccountInstruction(
          testWallet.publicKey,
          userCollateralAccount,
          adminAndUser.publicKey,
          collateralMint
        )
      );
      await provider.sendAndConfirm(tx, [testWallet]);
      await mintTo(
        provider.connection,
        testWallet,
        collateralMint,
        userCollateralAccount,
        testWallet,
        depositAmount.toNumber() * 10
      ); // Mint extra for multiple tests
    }
    console.log("Setup complete.\n");
  });

  it("Initializes the market!", async () => {
    await program.methods
      .initializeMarket(maxLeverage)
      .accounts({
        admin: adminAndUser.publicKey,
        marketSeed: marketSeed.publicKey,
        market,
        collateralMint,
        collateralVault,
        priceFeed: priceFeed,
        systemProgram: SystemProgram.programId,
        tokenProgram: TOKEN_PROGRAM_ID,
      })
      .rpc();
    const finalMarketState = await program.account.market.fetch(market);
    assert.ok(finalMarketState.admin.equals(adminAndUser.publicKey));
  });

  it("Creates a user profile!", async () => {
    try {
      await program.methods
        .createUserProfile()
        .accounts({
          user: adminAndUser.publicKey,
          userProfile,
          systemProgram: SystemProgram.programId,
        })
        .rpc();
    } catch (e) {
      console.log("User profile may already exist.");
    }
  });

  it("Deposits collateral", async () => {
    // ============================================================================
    // FIX 1: Check the CHANGE in collateral
    // ============================================================================
    const profileBefore = await program.account.userProfile.fetch(userProfile);
    const collateralBefore = profileBefore.collateral;

    await program.methods
      .depositCollateral(depositAmount)
      .accounts({
        user: adminAndUser.publicKey,
        userProfile,
        userCollateralAccount,
        marketSeed: marketSeed.publicKey,
        market,
        collateralVault,
        tokenProgram: TOKEN_PROGRAM_ID,
      })
      .rpc();

    const profileAfter = await program.account.userProfile.fetch(userProfile);
    const collateralAfter = profileAfter.collateral;

    assert.equal(
      collateralAfter.toString(),
      collateralBefore.add(depositAmount).toString()
    );
  });

  it("Opens a long position", async () => {
    // ============================================================================
    // FIX 2: Check the CHANGE in collateral
    // ============================================================================
    const entryPrice = BigInt(52 * 1e6);
    await program.methods
      .setMockPrice(new anchor.BN(entryPrice.toString()), -6)
      .accounts({ priceFeed: priceFeed })
      .rpc();

    const profileBefore = await program.account.userProfile.fetch(userProfile);
    const collateralBefore = profileBefore.collateral;

    await program.methods
      .openPosition(true, positionSize, leverage)
      .accounts({
        user: adminAndUser.publicKey,
        userProfile,
        marketSeed: marketSeed.publicKey,
        market,
        priceFeed: priceFeed,
      })
      .rpc();

    const profileAfter = await program.account.userProfile.fetch(userProfile);
    const requiredCollateral = positionSize
      .mul(new anchor.BN(1e6))
      .div(new anchor.BN(leverage));

    assert.equal(
      profileAfter.position.size.toString(),
      positionSize.toString()
    );
    assert.equal(
      profileAfter.position.entryPrice.toString(),
      entryPrice.toString()
    );
    assert.equal(
      profileAfter.collateral.toString(),
      collateralBefore.sub(requiredCollateral).toString()
    );
  });

  it("Closes the position", async () => {
    const profileBefore = await program.account.userProfile.fetch(userProfile);
    if (profileBefore.position.size.isZero()) return;

    const exitPrice = BigInt(55 * 1e6);
    await program.methods
      .setMockPrice(new anchor.BN(exitPrice.toString()), -6)
      .accounts({ priceFeed: priceFeed })
      .rpc();

    await program.methods
      .closePosition()
      .accounts({
        user: adminAndUser.publicKey,
        userProfile,
        marketSeed: marketSeed.publicKey,
        market,
        priceFeed: priceFeed,
      })
      .rpc();

    const profileAfter = await program.account.userProfile.fetch(userProfile);
    assert.equal(profileAfter.position.size.toNumber(), 0);
    // Note: This assertion might fail if multiple deposits were made, it's better to check for an increase
    assert.ok(
      profileAfter.collateral.gt(
        profileBefore.collateral.add(profileBefore.position.collateral)
      ),
      "Collateral should increase on profitable close"
    );
  });

  it("Withdraws collateral", async () => {
    const profileBefore = await program.account.userProfile.fetch(userProfile);
    const withdrawAmount = new anchor.BN(10 * 1e6);
    const userAccountBefore = await getAccount(
      provider.connection,
      userCollateralAccount
    );

    await program.methods
      .withdrawCollateral(withdrawAmount)
      .accounts({
        user: adminAndUser.publicKey,
        userProfile,
        userCollateralAccount,
        marketSeed: marketSeed.publicKey,
        market,
        collateralVault,
        tokenProgram: TOKEN_PROGRAM_ID,
      })
      .rpc();

    const profileAfter = await program.account.userProfile.fetch(userProfile);
    const userAccountAfter = await getAccount(
      provider.connection,
      userCollateralAccount
    );

    assert.equal(
      profileAfter.collateral.toString(),
      profileBefore.collateral.sub(withdrawAmount).toString()
    );
    assert.equal(
      userAccountAfter.amount.toString(),
      (userAccountBefore.amount + BigInt(withdrawAmount.toString())).toString()
    );
  });
});
