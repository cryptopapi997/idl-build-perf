use anchor_lang::prelude::*;
use crate::state::Account53;

#[derive(Accounts)]
pub struct UseAccount53<'info> {
    #[account(mut)]
    pub account: Account<'info, Account53>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount53>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
