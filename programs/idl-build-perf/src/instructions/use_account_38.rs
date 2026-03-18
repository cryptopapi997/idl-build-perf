use anchor_lang::prelude::*;
use crate::state::Account38;

#[derive(Accounts)]
pub struct UseAccount38<'info> {
    #[account(mut)]
    pub account: Account<'info, Account38>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount38>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
