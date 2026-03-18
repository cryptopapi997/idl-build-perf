use anchor_lang::prelude::*;
use crate::state::Account1;

#[derive(Accounts)]
pub struct UseAccount1<'info> {
    #[account(mut)]
    pub account: Account<'info, Account1>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount1>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
