use anchor_lang::prelude::*;
use crate::state::Account39;

#[derive(Accounts)]
pub struct UseAccount39<'info> {
    #[account(mut)]
    pub account: Account<'info, Account39>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount39>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
