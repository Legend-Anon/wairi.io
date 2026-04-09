import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Treasury } from "../target/types/treasury";
import { UserProfile } from "../target/types/user_profile";
import { PublicKey, Keypair, SystemProgram } from "@solana/web3.js";
import {
  createMint,
  TOKEN_PROGRAM_ID,
} from "@solana/spl-token";
import { assert } from "chai";

describe("Wairi Protocol — Full Integration", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const treasuryProgram = anchor.workspace.Treasury as Program<Treasury>;
  const profileProgram = anchor.workspace
    .UserProfile as Program<UserProfile>;

  const admin = Keypair.generate();
  const user = Keypair.generate();
  const referrer = Keypair.generate();

  let usdcMint: PublicKey;

  // ─── Treasury PDAs ─────────────────────────────────────────────────────────

  const [treasuryConfigPda] = PublicKey.findProgramAddressSync(
    [Buffer.from("treasury_config")],
    treasuryProgram.programId
  );
  const [feeAccountingPda] = PublicKey.findProgramAddressSync(
    [Buffer.from("fee_accounting")],
    treasuryProgram.programId
  );

  // ─── UserProfile PDAs ──────────────────────────────────────────────────────

  const [profileConfigPda] = PublicKey.findProgramAddressSync(
    [Buffer.from("profile_config")],
    profileProgram.programId
  );
  const [userProfilePda] = PublicKey.findProgramAddressSync(
    [Buffer.from("profile"), user.publicKey.toBuffer()],
    profileProgram.programId
  );

  // ─── Treasury Referral PDAs ────────────────────────────────────────────────

  const [referralPda] = PublicKey.findProgramAddressSync(
    [Buffer.from("referral"), user.publicKey.toBuffer()],
    treasuryProgram.programId
  );

  const treasuryTokenAccountKp = Keypair.generate();
  const rescueAddress = Keypair.generate().publicKey;

  before(async () => {
    for (const kp of [admin, user, referrer]) {
      const sig = await provider.connection.requestAirdrop(
        kp.publicKey,
        10 * anchor.web3.LAMPORTS_PER_SOL
      );
      await provider.connection.confirmTransaction(sig, "confirmed");
    }

    usdcMint = await createMint(
      provider.connection,
      admin,
      admin.publicKey,
      null,
      6
    );
  });

  // ═══════════════════════════════════════════════════════════════════════════
  // TREASURY TESTS
  // ═══════════════════════════════════════════════════════════════════════════

  describe("Treasury", () => {
    it("Initializes the Treasury", async () => {
      await treasuryProgram.methods
        .initialize(rescueAddress)
        .accounts({
          admin: admin.publicKey,
          treasuryConfig: treasuryConfigPda,
          feeAccounting: feeAccountingPda,
          usdcMint: usdcMint,
          treasuryTokenAccount: treasuryTokenAccountKp.publicKey,
          systemProgram: SystemProgram.programId,
          tokenProgram: TOKEN_PROGRAM_ID,
        })
        .signers([admin, treasuryTokenAccountKp])
        .rpc();

      const config = await treasuryProgram.account.treasuryConfig.fetch(
        treasuryConfigPda
      );
      assert.ok(config.admin.equals(admin.publicKey));
      assert.ok(config.usdcMint.equals(usdcMint));
      assert.ok(config.rescueAddress.equals(rescueAddress));
      assert.equal(config.paused, false);
      assert.equal(config.totalFeesCollected.toNumber(), 0);
      console.log(
        "    ✓ Treasury initialized:",
        treasuryConfigPda.toBase58()
      );
    });

    it("Records a $5 standard fee", async () => {
      const feeAmount = new anchor.BN(5 * 1_000_000);

      await treasuryProgram.methods
        .recordFee(feeAmount, 0) // 0 = Standard
        .accounts({
          authority: admin.publicKey,
          treasuryConfig: treasuryConfigPda,
          feeAccounting: feeAccountingPda,
        })
        .signers([admin])
        .rpc();

      const config = await treasuryProgram.account.treasuryConfig.fetch(
        treasuryConfigPda
      );
      assert.equal(config.totalFeesCollected.toNumber(), 5_000_000);

      const fees = await treasuryProgram.account.feeAccounting.fetch(
        feeAccountingPda
      );
      assert.equal(fees.standardFees.toNumber(), 5_000_000);
      console.log("    ✓ $5 standard fee recorded");
    });

    it("Records a $10 jackpot fee", async () => {
      const feeAmount = new anchor.BN(10 * 1_000_000);

      await treasuryProgram.methods
        .recordFee(feeAmount, 1) // 1 = Jackpot
        .accounts({
          authority: admin.publicKey,
          treasuryConfig: treasuryConfigPda,
          feeAccounting: feeAccountingPda,
        })
        .signers([admin])
        .rpc();

      const fees = await treasuryProgram.account.feeAccounting.fetch(
        feeAccountingPda
      );
      assert.equal(fees.jackpotFees.toNumber(), 10_000_000);

      const config = await treasuryProgram.account.treasuryConfig.fetch(
        treasuryConfigPda
      );
      assert.equal(config.totalFeesCollected.toNumber(), 15_000_000);
      console.log("    ✓ $10 jackpot fee recorded — Total: $15");
    });

    it("Registers a referral for user", async () => {
      await treasuryProgram.methods
        .registerReferral(referrer.publicKey, PublicKey.default)
        .accounts({
          admin: admin.publicKey,
          user: user.publicKey,
          referralAccount: referralPda,
          systemProgram: SystemProgram.programId,
        })
        .signers([admin])
        .rpc();

      const ref = await treasuryProgram.account.referralAccount.fetch(
        referralPda
      );
      assert.ok(ref.owner.equals(user.publicKey));
      assert.ok(ref.referrer.equals(referrer.publicKey));
      assert.equal(ref.unclaimedCommission.toNumber(), 0);
      console.log("    ✓ Referral: user → referrer");
    });

    it("Pauses treasury, rejects operations, then unpauses", async () => {
      await treasuryProgram.methods
        .setPaused(true)
        .accounts({
          admin: admin.publicKey,
          treasuryConfig: treasuryConfigPda,
        })
        .signers([admin])
        .rpc();

      let config = await treasuryProgram.account.treasuryConfig.fetch(
        treasuryConfigPda
      );
      assert.equal(config.paused, true);

      // Should fail while paused
      try {
        await treasuryProgram.methods
          .recordFee(new anchor.BN(1_000_000), 0)
          .accounts({
            authority: admin.publicKey,
            treasuryConfig: treasuryConfigPda,
            feeAccounting: feeAccountingPda,
          })
          .signers([admin])
          .rpc();
        assert.fail("Should have thrown TreasuryPaused");
      } catch (err: any) {
        assert.include(err.toString(), "TreasuryPaused");
      }

      // Unpause
      await treasuryProgram.methods
        .setPaused(false)
        .accounts({
          admin: admin.publicKey,
          treasuryConfig: treasuryConfigPda,
        })
        .signers([admin])
        .rpc();

      config = await treasuryProgram.account.treasuryConfig.fetch(
        treasuryConfigPda
      );
      assert.equal(config.paused, false);
      console.log("    ✓ Pause/unpause cycle works");
    });
  });

  // ═══════════════════════════════════════════════════════════════════════════
  // USER PROFILE TESTS
  // ═══════════════════════════════════════════════════════════════════════════

  describe("UserProfile", () => {
    it("Initializes ProfileConfig", async () => {
      await profileProgram.methods
        .initialize()
        .accounts({
          admin: admin.publicKey,
          profileConfig: profileConfigPda,
          systemProgram: SystemProgram.programId,
        })
        .signers([admin])
        .rpc();

      const config = await profileProgram.account.profileConfig.fetch(
        profileConfigPda
      );
      assert.ok(config.admin.equals(admin.publicKey));
      console.log(
        "    ✓ ProfileConfig:",
        profileConfigPda.toBase58()
      );
    });

    it("Creates a user profile", async () => {
      await profileProgram.methods
        .createProfile()
        .accounts({
          user: user.publicKey,
          userProfile: userProfilePda,
          systemProgram: SystemProgram.programId,
        })
        .signers([user])
        .rpc();

      const profile = await profileProgram.account.userProfile.fetch(
        userProfilePda
      );
      assert.ok(profile.owner.equals(user.publicKey));
      assert.equal(profile.xpPoints.toNumber(), 0);
      assert.equal(profile.xpLevel, 0);
      assert.equal(profile.maxPositionSize.toNumber(), 10_000_000);
      assert.equal(profile.currentStreak, 0);
      assert.equal(profile.totalTrades, 0);
      assert.deepEqual(profile.fundedStatus, { inactive: {} });
      console.log("    ✓ Profile created for user");
    });

    it("Awards 500 XP to user", async () => {
      const xpToAdd = new anchor.BN(500);

      await profileProgram.methods
        .updateXp(xpToAdd)
        .accounts({
          authority: admin.publicKey,   // field name is "authority" in Rust
          profileConfig: profileConfigPda,
          userProfile: userProfilePda,
        })
        .signers([admin])
        .rpc();

      const profile = await profileProgram.account.userProfile.fetch(
        userProfilePda
      );
      assert.equal(profile.xpPoints.toNumber(), 500);
      assert.equal(profile.xpLevel, 1, "Level up to Silver at 500 XP");
      assert.equal(
        profile.maxPositionSize.toNumber(),
        50_000_000,
        "Max: $50"
      );
      console.log(
        "    ✓ 500 XP → Level 1 (Silver), Max $50"
      );
    });

    it("Builds a 3-win streak", async () => {
      for (let i = 0; i < 3; i++) {
        await profileProgram.methods
          .updateStreak(true)
          .accounts({
            authority: admin.publicKey,  // field name is "authority" in Rust
            profileConfig: profileConfigPda,
            userProfile: userProfilePda,
          })
          .signers([admin])
          .rpc();
      }

      const profile = await profileProgram.account.userProfile.fetch(
        userProfilePda
      );
      assert.equal(profile.currentStreak, 3);
      assert.equal(profile.longestStreak, 3);
      assert.equal(profile.totalTrades, 3);
      assert.equal(profile.winningTrades, 3);
      assert.equal(profile.xpMultiplierBps, 15000, "1.5x at 3 streak");
      console.log("    ✓ 3-win streak 🔥 | XP Multiplier: 1.5x");
    });

    it("Loss resets current streak but preserves longest", async () => {
      await profileProgram.methods
        .updateStreak(false)
        .accounts({
          authority: admin.publicKey,
          profileConfig: profileConfigPda,
          userProfile: userProfilePda,
        })
        .signers([admin])
        .rpc();

      const profile = await profileProgram.account.userProfile.fetch(
        userProfilePda
      );
      assert.equal(profile.currentStreak, 0);
      assert.equal(profile.longestStreak, 3);
      assert.equal(profile.totalTrades, 4);
      assert.equal(profile.xpMultiplierBps, 10000, "Back to 1x");
      console.log("    ✓ Loss → Streak 0, longest=3, multiplier=1x");
    });

    it("XP multiplier applies correctly after new streak", async () => {
      // Build 5-win streak for 2x multiplier
      for (let i = 0; i < 5; i++) {
        await profileProgram.methods
          .updateStreak(true)
          .accounts({
            authority: admin.publicKey,
            profileConfig: profileConfigPda,
            userProfile: userProfilePda,
          })
          .signers([admin])
          .rpc();
      }

      let profile = await profileProgram.account.userProfile.fetch(
        userProfilePda
      );
      assert.equal(profile.currentStreak, 5);
      assert.equal(profile.longestStreak, 5);
      assert.equal(profile.xpMultiplierBps, 20000, "2x at 5 streak");

      // Award 1000 raw XP → should be 2000 with 2x multiplier
      await profileProgram.methods
        .updateXp(new anchor.BN(1000))
        .accounts({
          authority: admin.publicKey,
          profileConfig: profileConfigPda,
          userProfile: userProfilePda,
        })
        .signers([admin])
        .rpc();

      profile = await profileProgram.account.userProfile.fetch(
        userProfilePda
      );
      // 500 (initial) + 2000 (1000 * 2x) = 2500
      assert.equal(profile.xpPoints.toNumber(), 2500);
      assert.equal(profile.xpLevel, 2, "Level 2 at 2000+ XP");
      assert.equal(
        profile.maxPositionSize.toNumber(),
        250_000_000,
        "Max: $250"
      );
      console.log(
        "    ✓ 5-streak 2x: 1000 raw → 2000 XP → Total 2500 → Level 2, Max $250"
      );
    });
  });

  // ═══════════════════════════════════════════════════════════════════════════
  // FINAL SUMMARY
  // ═══════════════════════════════════════════════════════════════════════════

  describe("Summary", () => {
    it("Prints final protocol state", async () => {
      const treasuryConfig =
        await treasuryProgram.account.treasuryConfig.fetch(treasuryConfigPda);
      const fees = await treasuryProgram.account.feeAccounting.fetch(
        feeAccountingPda
      );
      const profile = await profileProgram.account.userProfile.fetch(
        userProfilePda
      );

      console.log("\n  ══════════════════════════════════════");
      console.log("  ✨ WAIRI PROTOCOL — FINAL STATE");
      console.log("  ══════════════════════════════════════");
      console.log(
        `  Treasury Fees:    $${(
          treasuryConfig.totalFeesCollected.toNumber() / 1_000_000
        ).toFixed(2)}`
      );
      console.log(
        `    Standard:       $${(fees.standardFees.toNumber() / 1_000_000).toFixed(2)}`
      );
      console.log(
        `    Jackpot:        $${(fees.jackpotFees.toNumber() / 1_000_000).toFixed(2)}`
      );
      console.log(`  User XP:          ${profile.xpPoints.toNumber()}`);
      console.log(`  User Level:       ${profile.xpLevel}`);
      console.log(`  Max Position:     $${profile.maxPositionSize.toNumber() / 1_000_000}`);
      console.log(`  Win Streak:       ${profile.currentStreak}`);
      console.log(`  Best Streak:      ${profile.longestStreak}`);
      console.log(`  Total Trades:     ${profile.totalTrades}`);
      console.log(`  Win Rate:         ${((profile.winningTrades / profile.totalTrades) * 100).toFixed(0)}%`);
      console.log(`  XP Multiplier:    ${profile.xpMultiplierBps / 10000}x`);
      console.log("  ══════════════════════════════════════\n");
    });
  });
});
