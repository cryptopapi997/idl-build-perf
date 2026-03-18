use anchor_lang::prelude::*;
use crate::state::Account84;

#[derive(Accounts)]
pub struct UseAccount84<'info> {
    #[account(mut)]
    pub account: Account<'info, Account84>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount84>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
