use anchor_lang::prelude::*;
use crate::state::Account74;

#[derive(Accounts)]
pub struct UseAccount74<'info> {
    #[account(mut)]
    pub account: Account<'info, Account74>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount74>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
