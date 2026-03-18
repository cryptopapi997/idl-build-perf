use anchor_lang::prelude::*;
use crate::state::Account24;

#[derive(Accounts)]
pub struct UseAccount24<'info> {
    #[account(mut)]
    pub account: Account<'info, Account24>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount24>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
