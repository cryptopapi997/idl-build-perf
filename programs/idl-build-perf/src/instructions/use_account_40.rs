use anchor_lang::prelude::*;
use crate::state::Account40;

#[derive(Accounts)]
pub struct UseAccount40<'info> {
    #[account(mut)]
    pub account: Account<'info, Account40>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount40>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
