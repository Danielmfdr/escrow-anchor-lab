import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { expect } from "chai";
import {
  createMint,
  getAccount,
  getAssociatedTokenAddressSync,
  getOrCreateAssociatedTokenAccount,
  mintTo,
  TOKEN_PROGRAM_ID,
} from "@solana/spl-token";
import { Keypair, LAMPORTS_PER_SOL, PublicKey, SystemProgram } from "@solana/web3.js";
import { EscrowAnchorDemo } from "../target/types/escrow_anchor_demo";

describe("escrow-anchor", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.escrowAnchorDemo as Program<EscrowAnchorDemo>;
  const maker = (provider.wallet as anchor.Wallet).payer;
  const taker = Keypair.generate();

  const decimals = 6;
  const escrowId = new anchor.BN(1);
  const makerAmount = new anchor.BN(1_500_000);
  const takerAmount = new anchor.BN(2_250_000);

  let mintA: PublicKey;
  let mintB: PublicKey;
  let makerTokenA: PublicKey;
  let makerTokenB: PublicKey;
  let takerTokenA: PublicKey;
  let takerTokenB: PublicKey;

  const [escrowPda] = PublicKey.findProgramAddressSync(
    [
      Buffer.from("escrow"),
      maker.publicKey.toBuffer(),
      escrowId.toArrayLike(Buffer, "le", 8),
    ],
    program.programId,
  );

  const [vaultAuthorityPda] = PublicKey.findProgramAddressSync(
    [Buffer.from("vault_authority"), escrowPda.toBuffer()],
    program.programId,
  );

  const [vaultA] = PublicKey.findProgramAddressSync(
    [Buffer.from("vault_a"), escrowPda.toBuffer()],
    program.programId,
  );

  const [vaultB] = PublicKey.findProgramAddressSync(
    [Buffer.from("vault_b"), escrowPda.toBuffer()],
    program.programId,
  );

  before(async () => {
    const signature = await provider.connection.requestAirdrop(
      taker.publicKey,
      2 * LAMPORTS_PER_SOL,
    );
    const latestBlockhash = await provider.connection.getLatestBlockhash();
    await provider.connection.confirmTransaction(
      {
        signature,
        ...latestBlockhash,
      },
      "confirmed",
    );

    mintA = await createMint(
      provider.connection,
      maker,
      maker.publicKey,
      null,
      decimals,
      undefined,
      undefined,
      TOKEN_PROGRAM_ID,
    );

    mintB = await createMint(
      provider.connection,
      maker,
      maker.publicKey,
      null,
      decimals,
      undefined,
      undefined,
      TOKEN_PROGRAM_ID,
    );

    makerTokenA = (
      await getOrCreateAssociatedTokenAccount(
        provider.connection,
        maker,
        mintA,
        maker.publicKey,
      )
    ).address;

    makerTokenB = (
      await getOrCreateAssociatedTokenAccount(
        provider.connection,
        maker,
        mintB,
        maker.publicKey,
      )
    ).address;

    takerTokenA = (
      await getOrCreateAssociatedTokenAccount(
        provider.connection,
        maker,
        mintA,
        taker.publicKey,
      )
    ).address;

    takerTokenB = (
      await getOrCreateAssociatedTokenAccount(
        provider.connection,
        maker,
        mintB,
        taker.publicKey,
      )
    ).address;

    await mintTo(
      provider.connection,
      maker,
      mintA,
      makerTokenA,
      maker.publicKey,
      makerAmount.toNumber(),
      [],
      undefined,
      TOKEN_PROGRAM_ID,
    );

    await mintTo(
      provider.connection,
      maker,
      mintB,
      takerTokenB,
      maker.publicKey,
      takerAmount.toNumber(),
      [],
      undefined,
      TOKEN_PROGRAM_ID,
    );
  });

  it("runs the happy path end to end", async () => {
    await program.methods
      .initializeEscrow(escrowId, makerAmount, takerAmount)
      .accounts({
        maker: maker.publicKey,
        taker: taker.publicKey,
        mintA,
        mintB,
        escrow: escrowPda,
        vaultAuthority: vaultAuthorityPda,
        vaultA,
        vaultB,
        tokenProgram: TOKEN_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    await program.methods
      .depositMaker()
      .accounts({
        maker: maker.publicKey,
        escrow: escrowPda,
        mintA,
        makerTokenA,
        vaultAuthority: vaultAuthorityPda,
        vaultA,
        tokenProgram: TOKEN_PROGRAM_ID,
      })
      .rpc();

    await program.methods
      .depositTaker()
      .accounts({
        taker: taker.publicKey,
        escrow: escrowPda,
        mintB,
        takerTokenB,
        vaultAuthority: vaultAuthorityPda,
        vaultB,
        tokenProgram: TOKEN_PROGRAM_ID,
      })
      .signers([taker])
      .rpc();

    await program.methods
      .confirmMaker()
      .accounts({
        maker: maker.publicKey,
        escrow: escrowPda,
      })
      .rpc();

    await program.methods
      .confirmTaker()
      .accounts({
        taker: taker.publicKey,
        escrow: escrowPda,
      })
      .signers([taker])
      .rpc();

    await program.methods
      .settle()
      .accounts({
        escrow: escrowPda,
        maker: maker.publicKey,
        taker: taker.publicKey,
        mintA,
        mintB,
        makerReceiveB: makerTokenB,
        takerReceiveA: takerTokenA,
        vaultAuthority: vaultAuthorityPda,
        vaultA,
        vaultB,
        tokenProgram: TOKEN_PROGRAM_ID,
      })
      .rpc();

    const makerAFinal = await getAccount(provider.connection, makerTokenA, undefined, TOKEN_PROGRAM_ID);
    const makerBFinal = await getAccount(provider.connection, makerTokenB, undefined, TOKEN_PROGRAM_ID);
    const takerAFinal = await getAccount(provider.connection, takerTokenA, undefined, TOKEN_PROGRAM_ID);
    const takerBFinal = await getAccount(provider.connection, takerTokenB, undefined, TOKEN_PROGRAM_ID);
    const escrowState = await program.account.escrow.fetch(escrowPda);

    expect(makerAFinal.amount).to.equal(BigInt(0));
    expect(makerBFinal.amount).to.equal(BigInt(takerAmount.toString()));
    expect(takerAFinal.amount).to.equal(BigInt(makerAmount.toString()));
    expect(takerBFinal.amount).to.equal(BigInt(0));
    expect(escrowState.settled).to.equal(true);
    expect(escrowState.cancelled).to.equal(false);

    const vaultAInfo = await provider.connection.getAccountInfo(vaultA);
    const vaultBInfo = await provider.connection.getAccountInfo(vaultB);
    expect(vaultAInfo).to.equal(null);
    expect(vaultBInfo).to.equal(null);
  });

  it("derives user ATAs as expected", async () => {
    expect(makerTokenA.equals(getAssociatedTokenAddressSync(mintA, maker.publicKey))).to.equal(true);
    expect(makerTokenB.equals(getAssociatedTokenAddressSync(mintB, maker.publicKey))).to.equal(true);
    expect(takerTokenA.equals(getAssociatedTokenAddressSync(mintA, taker.publicKey))).to.equal(true);
    expect(takerTokenB.equals(getAssociatedTokenAddressSync(mintB, taker.publicKey))).to.equal(true);
  });
});

