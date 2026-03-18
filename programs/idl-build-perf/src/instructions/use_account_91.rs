use anchor_lang::prelude::*;
use crate::state::Account91;

#[derive(Accounts)]
pub struct UseAccount91<'info> {
    #[account(mut)]
    pub account: Account<'info, Account91>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount91>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
