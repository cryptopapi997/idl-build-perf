use anchor_lang::prelude::*;
use crate::state::Account18;

#[derive(Accounts)]
pub struct UseAccount18<'info> {
    #[account(mut)]
    pub account: Account<'info, Account18>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount18>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
