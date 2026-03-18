use anchor_lang::prelude::*;
use crate::state::Account86;

#[derive(Accounts)]
pub struct UseAccount86<'info> {
    #[account(mut)]
    pub account: Account<'info, Account86>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount86>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
