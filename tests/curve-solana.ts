import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { CurveSolana } from "../target/types/curve_solana";

describe("curve-solana", () => {
  // Configure the client to use the local cluster.
  anchor.setProvider(anchor.AnchorProvider.env());

  const program = anchor.workspace.curveSolana as Program<CurveSolana>;

  it("Is initialized!", async () => {
    // Add your test here.
    const tx = await program.methods.initializeFactory().rpc();
    console.log("Your transaction signature", tx);
  });
});
