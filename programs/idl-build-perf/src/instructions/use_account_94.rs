use anchor_lang::prelude::*;
use crate::state::Account94;

#[derive(Accounts)]
pub struct UseAccount94<'info> {
    #[account(mut)]
    pub account: Account<'info, Account94>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount94>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
