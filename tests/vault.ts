import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Vault } from "../target/types/vault";
import { PublicKey, Keypair, SystemProgram } from "@solana/web3.js";
import {
  createMint,
  createAccount,
  mintTo,
  getAccount,
  TOKEN_PROGRAM_ID,
} from "@solana/spl-token";
import { assert } from "chai";

describe("vault", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.Vault as Program<Vault>;

  const admin = Keypair.generate();
  const user = Keypair.generate();
  const user2 = Keypair.generate();
  const treasuryKeypair = Keypair.generate();
  const treasuryAddress = treasuryKeypair.publicKey;

  const vaultTokenAccountKp = Keypair.generate();
  let usdcMint: PublicKey;
  let userTokenAccount: PublicKey;
  let user2TokenAccount: PublicKey;
  let treasuryTokenAccount: PublicKey;

  // PDAs
  const [vaultConfigPda] = PublicKey.findProgramAddressSync(
    [Buffer.from("vault_config")],
    program.programId
  );
  const [userBalancePda] = PublicKey.findProgramAddressSync(
    [Buffer.from("balance"), user.publicKey.toBuffer()],
    program.programId
  );
  const [user2BalancePda] = PublicKey.findProgramAddressSync(
    [Buffer.from("balance"), user2.publicKey.toBuffer()],
    program.programId
  );

  const marketId = new anchor.BN(1);
  const marketIdBuffer = Buffer.alloc(8);
  marketIdBuffer.writeBigUInt64LE(BigInt(1));

  const [marketPda] = PublicKey.findProgramAddressSync(
    [Buffer.from("market"), marketIdBuffer],
    program.programId
  );
  const [userPositionPda] = PublicKey.findProgramAddressSync(
    [Buffer.from("position"), marketIdBuffer, user.publicKey.toBuffer()],
    program.programId
  );
  const [user2PositionPda] = PublicKey.findProgramAddressSync(
    [Buffer.from("position"), marketIdBuffer, user2.publicKey.toBuffer()],
    program.programId
  );

  before(async () => {
    // Airdrop SOL
    for (const kp of [admin, user, user2, treasuryKeypair]) {
      const sig = await provider.connection.requestAirdrop(
        kp.publicKey,
        10 * anchor.web3.LAMPORTS_PER_SOL
      );
      await provider.connection.confirmTransaction(sig, "confirmed");
    }

    // Create mock USDC mint (6 decimals)
    usdcMint = await createMint(
      provider.connection,
      admin,
      admin.publicKey,
      null,
      6
    );

    // Create user token accounts and mint USDC
    userTokenAccount = await createAccount(
      provider.connection,
      user,
      usdcMint,
      user.publicKey
    );
    await mintTo(
      provider.connection,
      admin,
      usdcMint,
      userTokenAccount,
      admin,
      1000 * 1_000_000
    );

    user2TokenAccount = await createAccount(
      provider.connection,
      user2,
      usdcMint,
      user2.publicKey
    );
    await mintTo(
      provider.connection,
      admin,
      usdcMint,
      user2TokenAccount,
      admin,
      1000 * 1_000_000
    );

    // Create treasury's USDC token account (owned by treasury address)
    treasuryTokenAccount = await createAccount(
      provider.connection,
      treasuryKeypair,
      usdcMint,
      treasuryKeypair.publicKey
    );
  });

  // ─── 1. Initialize ──────────────────────────────────────────────────────────

  it("Initializes the Vault", async () => {
    await program.methods
      .initialize(treasuryAddress)
      .accounts({
        admin: admin.publicKey,
        vaultConfig: vaultConfigPda,
        usdcMint: usdcMint,
        vaultTokenAccount: vaultTokenAccountKp.publicKey,
        systemProgram: SystemProgram.programId,
        tokenProgram: TOKEN_PROGRAM_ID,
        rent: anchor.web3.SYSVAR_RENT_PUBKEY,
      })
      .signers([admin, vaultTokenAccountKp])
      .rpc();

    const config = await program.account.vaultConfig.fetch(vaultConfigPda);
    assert.ok(config.admin.equals(admin.publicKey));
    assert.ok(config.usdcMint.equals(usdcMint));
    assert.ok(config.treasury.equals(treasuryAddress));
    assert.equal(config.totalDeposited.toNumber(), 0);
    assert.equal(config.paused, false);
    console.log("    ✓ VaultConfig PDA:", vaultConfigPda.toBase58());
  });

  // ─── 2. Deposit ─────────────────────────────────────────────────────────────

  it("User deposits 100 USDC", async () => {
    const depositAmount = new anchor.BN(100 * 1_000_000);

    await program.methods
      .deposit(depositAmount)
      .accounts({
        user: user.publicKey,
        vaultConfig: vaultConfigPda,
        userBalance: userBalancePda,
        userTokenAccount: userTokenAccount,
        vaultTokenAccount: vaultTokenAccountKp.publicKey,
        tokenProgram: TOKEN_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
      })
      .signers([user])
      .rpc();

    const balance = await program.account.userBalance.fetch(userBalancePda);
    assert.equal(balance.deposited.toNumber(), 100_000_000);
    assert.equal(balance.available.toNumber(), 100_000_000);
    assert.equal(balance.lockedInMarkets.toNumber(), 0);

    const vaultAccount = await getAccount(
      provider.connection,
      vaultTokenAccountKp.publicKey
    );
    assert.equal(Number(vaultAccount.amount), 100_000_000);
    console.log("    ✓ User balance: $100 available, Vault: $100");
  });

  it("User2 deposits 200 USDC", async () => {
    const depositAmount = new anchor.BN(200 * 1_000_000);

    await program.methods
      .deposit(depositAmount)
      .accounts({
        user: user2.publicKey,
        vaultConfig: vaultConfigPda,
        userBalance: user2BalancePda,
        userTokenAccount: user2TokenAccount,
        vaultTokenAccount: vaultTokenAccountKp.publicKey,
        tokenProgram: TOKEN_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
      })
      .signers([user2])
      .rpc();

    const balance = await program.account.userBalance.fetch(user2BalancePda);
    assert.equal(balance.deposited.toNumber(), 200_000_000);
    assert.equal(balance.available.toNumber(), 200_000_000);

    const config = await program.account.vaultConfig.fetch(vaultConfigPda);
    assert.equal(config.totalDeposited.toNumber(), 300_000_000);
    console.log("    ✓ User2: $200, Global deposits: $300");
  });

  // ─── 3. Create Market ───────────────────────────────────────────────────────

  it("Admin creates prediction market #1", async () => {
    const questionHash = Buffer.alloc(32);
    Buffer.from("Will BTC hit $100k?").copy(questionHash);
    const externalId = Buffer.alloc(32);
    Buffer.from("btc-100k-2026").copy(externalId);

    const closingTime = new anchor.BN(
      Math.floor(Date.now() / 1000) + 60 * 60
    );
    const feeType = 0; // Standard 2%

    await program.methods
      .createMarket(
        marketId,
        Array.from(questionHash) as any,
        Array.from(externalId) as any,
        closingTime,
        feeType
      )
      .accounts({
        admin: admin.publicKey,
        vaultConfig: vaultConfigPda,
        market: marketPda,
        systemProgram: SystemProgram.programId,
      })
      .signers([admin])
      .rpc();

    const market = await program.account.marketSettlement.fetch(marketPda);
    assert.equal(market.marketId.toNumber(), 1);
    assert.deepEqual(market.status, { open: {} });
    assert.deepEqual(market.feeType, { standard: {} });
    assert.equal(market.yesPool.toNumber(), 0);
    assert.equal(market.noPool.toNumber(), 0);
    console.log("    ✓ Market #1 created — OPEN");
  });

  // ─── 4. Enter Positions ─────────────────────────────────────────────────────

  it("User bets $50 YES", async () => {
    const amount = new anchor.BN(50 * 1_000_000);

    await program.methods
      .enterPosition(marketId, true, amount)
      .accounts({
        authority: admin.publicKey,
        user: user.publicKey,
        vaultConfig: vaultConfigPda,
        market: marketPda,
        userBalance: userBalancePda,
        position: userPositionPda,
        systemProgram: SystemProgram.programId,
      })
      .signers([admin])
      .rpc();

    const balance = await program.account.userBalance.fetch(userBalancePda);
    assert.equal(balance.available.toNumber(), 50_000_000);
    assert.equal(balance.lockedInMarkets.toNumber(), 50_000_000);

    const position = await program.account.userPosition.fetch(userPositionPda);
    assert.equal(position.yesAmount.toNumber(), 50_000_000);
    assert.equal(position.claimed, false);

    const market = await program.account.marketSettlement.fetch(marketPda);
    assert.equal(market.yesPool.toNumber(), 50_000_000);
    console.log("    ✓ User: $50 YES — Pool: YES=$50");
  });

  it("User2 bets $100 NO", async () => {
    const amount = new anchor.BN(100 * 1_000_000);

    await program.methods
      .enterPosition(marketId, false, amount)
      .accounts({
        authority: admin.publicKey,
        user: user2.publicKey,
        vaultConfig: vaultConfigPda,
        market: marketPda,
        userBalance: user2BalancePda,
        position: user2PositionPda,
        systemProgram: SystemProgram.programId,
      })
      .signers([admin])
      .rpc();

    const market = await program.account.marketSettlement.fetch(marketPda);
    assert.equal(market.yesPool.toNumber(), 50_000_000);
    assert.equal(market.noPool.toNumber(), 100_000_000);
    console.log("    ✓ User2: $100 NO — Pool: YES=$50, NO=$100");
  });

  // ─── 5. Resolve Market (VOID) ──────────────────────────────────────────────

  it("Admin resolves market #1 as VOID (full refund)", async () => {
    await program.methods
      .resolveMarket(4) // 4 = VOID
      .accounts({
        admin: admin.publicKey,
        vaultConfig: vaultConfigPda,
        market: marketPda,
        vaultTokenAccount: vaultTokenAccountKp.publicKey,
        treasuryTokenAccount: treasuryTokenAccount,
        tokenProgram: TOKEN_PROGRAM_ID,
      })
      .signers([admin])
      .rpc();

    const market = await program.account.marketSettlement.fetch(marketPda);
    assert.deepEqual(market.status, { void: {} });
    assert.equal(market.feeSent.toNumber(), 0);
    assert.equal(market.netPool.toNumber(), 150_000_000);
    console.log("    ✓ Market VOID — $150 returned, $0 fees");
  });

  // ─── 6. Claim Payouts ───────────────────────────────────────────────────────

  it("User claims $50 VOID refund", async () => {
    await program.methods
      .claimPayout()
      .accounts({
        user: user.publicKey,
        vaultConfig: vaultConfigPda,
        market: marketPda,
        userBalance: userBalancePda,
        position: userPositionPda,
      })
      .signers([user])
      .rpc();

    const balance = await program.account.userBalance.fetch(userBalancePda);
    assert.equal(balance.available.toNumber(), 100_000_000);
    assert.equal(balance.lockedInMarkets.toNumber(), 0);

    const position = await program.account.userPosition.fetch(userPositionPda);
    assert.equal(position.claimed, true);
    console.log("    ✓ User claimed → $100 available");
  });

  it("User2 claims $100 VOID refund", async () => {
    await program.methods
      .claimPayout()
      .accounts({
        user: user2.publicKey,
        vaultConfig: vaultConfigPda,
        market: marketPda,
        userBalance: user2BalancePda,
        position: user2PositionPda,
      })
      .signers([user2])
      .rpc();

    const balance = await program.account.userBalance.fetch(user2BalancePda);
    assert.equal(balance.available.toNumber(), 200_000_000);
    assert.equal(balance.lockedInMarkets.toNumber(), 0);

    const position = await program.account.userPosition.fetch(
      user2PositionPda
    );
    assert.equal(position.claimed, true);
    console.log("    ✓ User2 claimed → $200 available");
  });

  // ─── 7. Withdraw ────────────────────────────────────────────────────────────

  it("User withdraws $25 USDC back to wallet", async () => {
    const withdrawAmount = new anchor.BN(25 * 1_000_000);

    await program.methods
      .withdraw(withdrawAmount)
      .accounts({
        user: user.publicKey,
        vaultConfig: vaultConfigPda,
        userBalance: userBalancePda,
        userTokenAccount: userTokenAccount,
        vaultTokenAccount: vaultTokenAccountKp.publicKey,
        tokenProgram: TOKEN_PROGRAM_ID,
      })
      .signers([user])
      .rpc();

    const balance = await program.account.userBalance.fetch(userBalancePda);
    assert.equal(balance.available.toNumber(), 75_000_000);

    const userAta = await getAccount(provider.connection, userTokenAccount);
    assert.equal(Number(userAta.amount), 925_000_000);

    const config = await program.account.vaultConfig.fetch(vaultConfigPda);
    assert.equal(config.totalWithdrawn.toNumber(), 25_000_000);
    console.log("    ✓ Withdrew $25 → Wallet: 925 USDC, Vault: $75");
  });

  // ─── 8. Error Cases ─────────────────────────────────────────────────────────

  it("Rejects double claim", async () => {
    try {
      await program.methods
        .claimPayout()
        .accounts({
          user: user.publicKey,
          vaultConfig: vaultConfigPda,
          market: marketPda,
          userBalance: userBalancePda,
          position: userPositionPda,
        })
        .signers([user])
        .rpc();
      assert.fail("Should have thrown AlreadyClaimed");
    } catch (err: any) {
      assert.include(err.toString(), "AlreadyClaimed");
      console.log("    ✓ Correctly rejected double claim");
    }
  });

  it("Rejects overdraft withdrawal", async () => {
    try {
      const tooMuch = new anchor.BN(999 * 1_000_000);
      await program.methods
        .withdraw(tooMuch)
        .accounts({
          user: user.publicKey,
          vaultConfig: vaultConfigPda,
          userBalance: userBalancePda,
          userTokenAccount: userTokenAccount,
          vaultTokenAccount: vaultTokenAccountKp.publicKey,
          tokenProgram: TOKEN_PROGRAM_ID,
        })
        .signers([user])
        .rpc();
      assert.fail("Should have thrown InsufficientBalance");
    } catch (err: any) {
      assert.include(err.toString(), "InsufficientBalance");
      console.log("    ✓ Correctly rejected overdraft");
    }
  });
});
