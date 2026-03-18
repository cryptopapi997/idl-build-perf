use anchor_lang::prelude::*;
use crate::state::Account8;

#[derive(Accounts)]
pub struct UseAccount8<'info> {
    #[account(mut)]
    pub account: Account<'info, Account8>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount8>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
