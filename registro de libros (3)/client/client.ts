// Client
import * as anchor from "@coral-xyz/anchor";

describe("library_system", () => {

  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.LibrarySystem;

  const loanAccount = anchor.web3.Keypair.generate();

  it("Create Loan", async () => {

    await program.methods
      .createLoan("El Principito", "Mariana", 7)
      .accounts({
        loanAccount: loanAccount.publicKey,
        user: provider.wallet.publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .signers([loanAccount])
      .rpc();

    console.log("Préstamo creado");
  });

  it("Read Loan", async () => {

    const account = await program.account.loanAccount.fetch(
      loanAccount.publicKey
    );

    console.log("Libro:", account.book);
    console.log("Persona:", account.borrower);
    console.log("Días:", account.days);
    console.log("Devuelto:", account.returned);
  });

  it("Update Loan", async () => {

    await program.methods
      .updateLoan("El Principito", "Mariana", 10)
      .accounts({
        loanAccount: loanAccount.publicKey,
      })
      .rpc();

    console.log("Préstamo actualizado");
  });

  it("Return Book", async () => {

    await program.methods
      .returnBook()
      .accounts({
        loanAccount: loanAccount.publicKey,
      })
      .rpc();

    console.log("Libro devuelto");
  });

  it("Delete Loan", async () => {

    await program.methods
      .deleteLoan()
      .accounts({
        loanAccount: loanAccount.publicKey,
        user: provider.wallet.publicKey,
      })
      .rpc();

    console.log("Registro eliminado");
  });

});