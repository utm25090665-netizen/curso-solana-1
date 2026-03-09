use anchor_lang::prelude::*;

declare_id!("9K4dPfiy79WP4oyo2Ugzwfv1FvTAWRor2STAXcDCsWay");

#[program]
pub mod library_system {
    use super::*;

    // CREATE
    pub fn create_loan(
        ctx: Context<CreateLoan>,
        book: String,
        borrower: String,
        days: u8,
    ) -> Result<()> {

        let loan = &mut ctx.accounts.loan_account;

        loan.book = book;
        loan.borrower = borrower;
        loan.days = days;
        loan.returned = false;

        Ok(())
    }

    // UPDATE
    pub fn update_loan(
        ctx: Context<UpdateLoan>,
        book: String,
        borrower: String,
        days: u8,
    ) -> Result<()> {

        let loan = &mut ctx.accounts.loan_account;

        loan.book = book;
        loan.borrower = borrower;
        loan.days = days;

        Ok(())
    }

    // RETURN BOOK
    pub fn return_book(ctx: Context<ReturnBook>) -> Result<()> {

        let loan = &mut ctx.accounts.loan_account;
        loan.returned = true;

        Ok(())
    }

    // DELETE
    pub fn delete_loan(_ctx: Context<DeleteLoan>) -> Result<()> {
        Ok(())
    }
}

#[derive(Accounts)]
pub struct CreateLoan<'info> {

    #[account(init, payer = user, space = 8 + 200)]
    pub loan_account: Account<'info, LoanAccount>,

    #[account(mut)]
    pub user: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct UpdateLoan<'info> {

    #[account(mut)]
    pub loan_account: Account<'info, LoanAccount>,
}

#[derive(Accounts)]
pub struct ReturnBook<'info> {

    #[account(mut)]
    pub loan_account: Account<'info, LoanAccount>,
}

#[derive(Accounts)]
pub struct DeleteLoan<'info> {

    #[account(mut, close = user)]
    pub loan_account: Account<'info, LoanAccount>,

    #[account(mut)]
    pub user: Signer<'info>,
}

#[account]
pub struct LoanAccount {

    pub book: String,
    pub borrower: String,
    pub days: u8,
    pub returned: bool,
}