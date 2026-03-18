use anchor_lang::prelude::*;
use crate::state::Account31;

#[derive(Accounts)]
pub struct UseAccount31<'info> {
    #[account(mut)]
    pub account: Account<'info, Account31>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount31>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
