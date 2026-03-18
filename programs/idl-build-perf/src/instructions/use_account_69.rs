use anchor_lang::prelude::*;
use crate::state::Account69;

#[derive(Accounts)]
pub struct UseAccount69<'info> {
    #[account(mut)]
    pub account: Account<'info, Account69>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount69>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
