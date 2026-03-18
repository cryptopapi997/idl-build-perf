use anchor_lang::prelude::*;
use crate::state::Account37;

#[derive(Accounts)]
pub struct UseAccount37<'info> {
    #[account(mut)]
    pub account: Account<'info, Account37>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount37>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
