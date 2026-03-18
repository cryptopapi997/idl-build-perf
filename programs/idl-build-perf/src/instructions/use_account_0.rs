use anchor_lang::prelude::*;
use crate::state::Account0;

#[derive(Accounts)]
pub struct UseAccount0<'info> {
    #[account(mut)]
    pub account: Account<'info, Account0>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount0>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
