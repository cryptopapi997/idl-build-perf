use anchor_lang::prelude::*;
use crate::state::Account98;

#[derive(Accounts)]
pub struct UseAccount98<'info> {
    #[account(mut)]
    pub account: Account<'info, Account98>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount98>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
