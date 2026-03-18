import * as anchor from "@anchor-lang/core";
import { Program } from "@anchor-lang/core";
import { IdlBuildPerf } from "../target/types/idl_build_perf";

describe("idl-build-perf", () => {
  // Configure the client to use the local cluster.
  anchor.setProvider(anchor.AnchorProvider.env());

  const program = anchor.workspace.idlBuildPerf as Program<IdlBuildPerf>;

  it("Is initialized!", async () => {
    // Add your test here.
    const tx = await program.methods.initialize().rpc();
    console.log("Your transaction signature", tx);
  });
});
