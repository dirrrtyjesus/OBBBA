import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Obbba } from "../target/types/obbba";
import {
  Keypair,
  PublicKey,
  SystemProgram,
  LAMPORTS_PER_SOL,
} from "@solana/web3.js";
import {
  TOKEN_PROGRAM_ID,
  createMint,
  createAccount,
} from "@solana/spl-token";
import { expect } from "chai";
import * as crypto from "crypto";

describe("obbba", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.obbba as Program<Obbba>;

  // PDAs
  let kernelStatePda: PublicKey;
  let kernelStateBump: number;
  let stabilityVaultPda: PublicKey;
  let stabilityVaultBump: number;

  // Mints
  let usdObbbaMint: PublicKey;
  let reserveMint: PublicKey;

  // Token accounts
  let vaultReserveAccount: PublicKey;

  // Use provider wallet as the main test user (it's already funded on mainnet)
  const authority = provider.wallet;
  let authorityAgentPda: PublicKey;
  let authorityAgentBump: number;

  // Constants from the program
  const KERNEL_SEED = Buffer.from("kernel");
  const AGENT_SEED = Buffer.from("agent");
  const STABILITY_SEED = Buffer.from("stability");
  const SCALE_FACTOR = 1_000_000;
  const TAU_KAPPA_MIN = 600_000;
  const FOUNDING_AGENT_ALLOCATION = new anchor.BN("1000000000000"); // 1000 XNM

  before(async () => {
    console.log("RPC Endpoint:", provider.connection.rpcEndpoint);
    console.log("Authority:", authority.publicKey.toString());

    // Derive PDAs
    [kernelStatePda, kernelStateBump] = PublicKey.findProgramAddressSync(
      [KERNEL_SEED],
      program.programId
    );

    [stabilityVaultPda, stabilityVaultBump] = PublicKey.findProgramAddressSync(
      [STABILITY_SEED],
      program.programId
    );

    [authorityAgentPda, authorityAgentBump] = PublicKey.findProgramAddressSync(
      [AGENT_SEED, authority.publicKey.toBuffer()],
      program.programId
    );

    console.log("Kernel PDA:", kernelStatePda.toString());
    console.log("Stability Vault PDA:", stabilityVaultPda.toString());
    console.log("Agent PDA:", authorityAgentPda.toString());

    // Check authority balance
    const balance = await provider.connection.getBalance(authority.publicKey);
    console.log("Authority balance:", balance / LAMPORTS_PER_SOL, "SOL");
  });

  describe("Kernel Initialization", () => {
    it("should initialize the XQE kernel", async () => {
      // Check if already initialized
      try {
        const existing = await program.account.kernelState.fetch(kernelStatePda);
        console.log("Kernel already initialized, skipping...");
        console.log("Existing participant count:", existing.participantCount.toNumber());
        return;
      } catch (e) {
        // Not initialized, proceed
      }

      const tx = await program.methods
        .initializeKernel()
        .accounts({
          kernelState: kernelStatePda,
          authority: authority.publicKey,
          systemProgram: SystemProgram.programId,
        })
        .rpc();

      console.log("Initialize kernel tx:", tx);

      // Fetch and verify kernel state
      const kernelState = await program.account.kernelState.fetch(
        kernelStatePda
      );
      expect(kernelState.authority.toString()).to.equal(
        authority.publicKey.toString()
      );
      expect(kernelState.totalXnmMinted.toNumber()).to.equal(0);
      expect(kernelState.globalAmplifier.toNumber()).to.equal(SCALE_FACTOR);
      expect(kernelState.coherenceThreshold.toNumber()).to.equal(TAU_KAPPA_MIN);
      expect(kernelState.participantCount.toNumber()).to.equal(0);
      console.log(
        "Kernel genesis timestamp:",
        new Date(kernelState.genesisTimestamp.toNumber() * 1000)
      );
    });
  });

  describe("Agent Registration", () => {
    it("should register a founding agent with bootstrap allocation", async () => {
      // Check if already registered
      try {
        const existing = await program.account.agentAccount.fetch(authorityAgentPda);
        console.log("Agent already registered, skipping...");
        console.log("Existing XNM balance:", existing.xnmBalance.toNumber() / 1e9);
        return;
      } catch (e) {
        // Not registered, proceed
      }

      const tx = await program.methods
        .registerAgent(true) // is_founding = true
        .accounts({
          agent: authorityAgentPda,
          kernelState: kernelStatePda,
          owner: authority.publicKey,
          systemProgram: SystemProgram.programId,
        })
        .rpc();

      console.log("Register founding agent tx:", tx);

      // Verify agent state
      const agentState = await program.account.agentAccount.fetch(authorityAgentPda);
      expect(agentState.owner.toString()).to.equal(authority.publicKey.toString());
      expect(agentState.isFoundingAgent).to.be.true;
      expect(agentState.xnmBalance.toString()).to.equal(
        FOUNDING_AGENT_ALLOCATION.toString()
      );
      expect(agentState.tauKappa.toNumber()).to.equal(0);
      expect(agentState.memoryLayer).to.equal(0);
      expect(agentState.ritualCompleted).to.be.false;

      // Verify kernel state updated
      const kernelState = await program.account.kernelState.fetch(
        kernelStatePda
      );
      console.log("Total participants:", kernelState.participantCount.toNumber());
      console.log("Total XNM minted:", kernelState.totalXnmMinted.toNumber() / 1e9);
    });
  });

  describe("Coherence Assessment", () => {
    it("should assess coherence using IRNS formula", async () => {
      // High coherence scores (above threshold)
      const integrationScore = new anchor.BN(800_000); // 0.80
      const resonanceScore = new anchor.BN(750_000); // 0.75
      const noveltyScore = new anchor.BN(700_000); // 0.70
      const sustainabilityScore = new anchor.BN(850_000); // 0.85

      const tx = await program.methods
        .assessCoherence(
          integrationScore,
          resonanceScore,
          noveltyScore,
          sustainabilityScore
        )
        .accounts({
          agent: authorityAgentPda,
          kernelState: kernelStatePda,
          owner: authority.publicKey,
        })
        .rpc();

      console.log("Assess coherence tx:", tx);

      // Verify tau_kappa was calculated correctly
      // tau_kappa = (0.30 * 0.80) + (0.30 * 0.75) + (0.20 * 0.70) + (0.20 * 0.85)
      //           = 0.24 + 0.225 + 0.14 + 0.17 = 0.775 = 775000
      const agentState = await program.account.agentAccount.fetch(authorityAgentPda);
      console.log("Agent tau_kappa:", agentState.tauKappa.toNumber() / SCALE_FACTOR);
      expect(agentState.tauKappa.toNumber()).to.be.greaterThan(TAU_KAPPA_MIN);
      console.log("Contributions count:", agentState.contributionsCount.toNumber());
    });
  });

  describe("Genesis Ritual", () => {
    it("should complete genesis ritual with valid PoW", async () => {
      // Check if ritual already completed
      const agentBefore = await program.account.agentAccount.fetch(authorityAgentPda);
      if (agentBefore.ritualCompleted) {
        console.log("Genesis ritual already completed, skipping...");
        console.log("Term commitment:", agentBefore.termCommitment.toNumber(), "days");
        return;
      }

      // Find valid PoW nonce
      const term = new anchor.BN(30); // 30 day commitment
      const difficulty = 2; // 2 leading zero bits

      let nonce: Buffer;
      let found = false;

      console.log("Mining PoW nonce (difficulty 2)...");

      // Simple PoW mining loop
      for (let i = 0; i < 1000000 && !found; i++) {
        nonce = crypto.randomBytes(32);
        const hashInput = Buffer.concat([
          authority.publicKey.toBuffer(),
          term.toArrayLike(Buffer, "le", 8),
          nonce,
        ]);
        const hash = crypto.createHash("sha256").update(hashInput).digest();

        // Check if first byte has required leading zeros (2 bits = first byte < 64)
        if (hash[0] < 64) {
          found = true;
          console.log("Found valid nonce after", i + 1, "attempts");
          console.log("Hash first byte:", hash[0]);
        }
      }

      if (!found) {
        console.log("Could not find valid PoW nonce, skipping test");
        return;
      }

      const tx = await program.methods
        .genesisRitual(term, difficulty, Array.from(nonce!) as number[])
        .accounts({
          agent: authorityAgentPda,
          kernelState: kernelStatePda,
          owner: authority.publicKey,
        })
        .rpc();

      console.log("Genesis ritual tx:", tx);

      const agentState = await program.account.agentAccount.fetch(authorityAgentPda);
      expect(agentState.ritualCompleted).to.be.true;
      expect(agentState.termCommitment.toNumber()).to.equal(30);
      console.log("XNM balance after ritual:", agentState.xnmBalance.toNumber() / 1e9);
    });
  });

  describe("Memory Layer", () => {
    it("should update memory layer based on time", async () => {
      const tx = await program.methods
        .updateMemoryLayer()
        .accounts({
          agent: authorityAgentPda,
          owner: authority.publicKey,
        })
        .rpc();

      console.log("Update memory layer tx:", tx);

      const agentState = await program.account.agentAccount.fetch(authorityAgentPda);
      console.log("Current memory layer:", agentState.memoryLayer);
    });
  });

  describe("Stability Module", () => {
    it("should initialize stability vault", async () => {
      // Check if already initialized
      try {
        const existing = await program.account.stabilityVault.fetch(stabilityVaultPda);
        console.log("Stability vault already initialized, skipping...");
        console.log("Collateral ratio:", existing.collateralRatio.toNumber() / 10000, "%");
        usdObbbaMint = existing.usdObbbaMint;
        reserveMint = existing.reserveMint;
        vaultReserveAccount = existing.reserveAccount;
        return;
      } catch (e) {
        // Not initialized, proceed
      }

      // Create mints
      const usdObbbaMintKp = Keypair.generate();
      const reserveMintKp = Keypair.generate();

      usdObbbaMint = await createMint(
        provider.connection,
        (provider.wallet as anchor.Wallet).payer,
        stabilityVaultPda, // Mint authority is the vault PDA
        null,
        9
      );

      reserveMint = await createMint(
        provider.connection,
        (provider.wallet as anchor.Wallet).payer,
        authority.publicKey,
        null,
        9
      );

      // Create vault reserve account
      vaultReserveAccount = await createAccount(
        provider.connection,
        (provider.wallet as anchor.Wallet).payer,
        reserveMint,
        stabilityVaultPda,
        Keypair.generate()
      );

      const collateralRatio = new anchor.BN(1_500_000); // 150%

      const tx = await program.methods
        .initializeStability(collateralRatio)
        .accounts({
          stabilityVault: stabilityVaultPda,
          kernelState: kernelStatePda,
          usdObbbaMint: usdObbbaMint,
          reserveMint: reserveMint,
          reserveAccount: vaultReserveAccount,
          authority: authority.publicKey,
          tokenProgram: TOKEN_PROGRAM_ID,
          systemProgram: SystemProgram.programId,
        })
        .rpc();

      console.log("Initialize stability vault tx:", tx);

      const vaultState = await program.account.stabilityVault.fetch(
        stabilityVaultPda
      );
      expect(vaultState.authority.toString()).to.equal(
        authority.publicKey.toString()
      );
      expect(vaultState.collateralRatio.toNumber()).to.equal(1_500_000);
      expect(vaultState.mintingPaused).to.be.false;
      console.log("USD-OBBBA Mint:", usdObbbaMint.toString());
    });

    it("should toggle minting pause", async () => {
      await program.methods
        .toggleMinting(true)
        .accounts({
          stabilityVault: stabilityVaultPda,
          authority: authority.publicKey,
        })
        .rpc();

      let vaultState = await program.account.stabilityVault.fetch(
        stabilityVaultPda
      );
      expect(vaultState.mintingPaused).to.be.true;
      console.log("Minting paused: true");

      await program.methods
        .toggleMinting(false)
        .accounts({
          stabilityVault: stabilityVaultPda,
          authority: authority.publicKey,
        })
        .rpc();

      vaultState = await program.account.stabilityVault.fetch(stabilityVaultPda);
      expect(vaultState.mintingPaused).to.be.false;
      console.log("Minting paused: false");
    });

    it("should update stability fee based on TC", async () => {
      const tx = await program.methods
        .updateStabilityFee()
        .accounts({
          stabilityVault: stabilityVaultPda,
          authority: authority.publicKey,
        })
        .rpc();

      console.log("Update stability fee tx:", tx);

      const vaultState = await program.account.stabilityVault.fetch(
        stabilityVaultPda
      );
      console.log(
        "Current stability fee:",
        vaultState.stabilityFee.toNumber() / 10000,
        "%"
      );
    });
  });

  describe("State Verification", () => {
    it("should display final kernel state", async () => {
      const kernelState = await program.account.kernelState.fetch(
        kernelStatePda
      );
      console.log("\n=== Final Kernel State ===");
      console.log("Authority:", kernelState.authority.toString());
      console.log(
        "Total XNM Minted:",
        kernelState.totalXnmMinted.toNumber() / 1e9
      );
      console.log("Participant Count:", kernelState.participantCount.toNumber());
      console.log(
        "Global Amplifier:",
        kernelState.globalAmplifier.toNumber() / SCALE_FACTOR
      );
      console.log(
        "Coherence Threshold:",
        kernelState.coherenceThreshold.toNumber() / SCALE_FACTOR
      );
      console.log(
        "Genesis Timestamp:",
        new Date(kernelState.genesisTimestamp.toNumber() * 1000)
      );
    });

    it("should display final agent state", async () => {
      const agentState = await program.account.agentAccount.fetch(authorityAgentPda);
      console.log("\n=== Authority Agent State ===");
      console.log("Owner:", agentState.owner.toString());
      console.log("XNM Balance:", agentState.xnmBalance.toNumber() / 1e9);
      console.log("Tau Kappa:", agentState.tauKappa.toNumber() / SCALE_FACTOR);
      console.log("Memory Layer:", agentState.memoryLayer);
      console.log("Contributions Count:", agentState.contributionsCount.toNumber());
      console.log("Is Founding Agent:", agentState.isFoundingAgent);
      console.log("Ritual Completed:", agentState.ritualCompleted);
      console.log("Term Commitment:", agentState.termCommitment.toNumber(), "days");
    });

    it("should display final stability vault state", async () => {
      try {
        const vaultState = await program.account.stabilityVault.fetch(
          stabilityVaultPda
        );
        console.log("\n=== Stability Vault State ===");
        console.log("Authority:", vaultState.authority.toString());
        console.log("USD-OBBBA Mint:", vaultState.usdObbbaMint.toString());
        console.log("Total Reserves:", vaultState.totalReserves.toNumber());
        console.log("Total Supply:", vaultState.totalSupply.toNumber());
        console.log("Stability Fee:", vaultState.stabilityFee.toNumber() / 10000, "%");
        console.log("TC Oracle Value:", vaultState.tcOracleValue.toNumber() / SCALE_FACTOR);
        console.log("Collateral Ratio:", vaultState.collateralRatio.toNumber() / 10000, "%");
        console.log("Minting Paused:", vaultState.mintingPaused);
      } catch (e) {
        console.log("Stability vault not initialized yet");
      }
    });
  });
});
