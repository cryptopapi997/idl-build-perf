use anchor_lang::prelude::*;
use crate::state::Account70;

#[derive(Accounts)]
pub struct UseAccount70<'info> {
    #[account(mut)]
    pub account: Account<'info, Account70>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount70>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
