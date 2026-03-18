use anchor_lang::prelude::*;
use crate::state::Account72;

#[derive(Accounts)]
pub struct UseAccount72<'info> {
    #[account(mut)]
    pub account: Account<'info, Account72>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount72>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
