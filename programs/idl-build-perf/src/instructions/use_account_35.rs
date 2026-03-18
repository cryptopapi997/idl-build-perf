use anchor_lang::prelude::*;
use crate::state::Account35;

#[derive(Accounts)]
pub struct UseAccount35<'info> {
    #[account(mut)]
    pub account: Account<'info, Account35>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount35>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
