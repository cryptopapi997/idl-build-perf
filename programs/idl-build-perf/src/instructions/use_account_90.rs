use anchor_lang::prelude::*;
use crate::state::Account90;

#[derive(Accounts)]
pub struct UseAccount90<'info> {
    #[account(mut)]
    pub account: Account<'info, Account90>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount90>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
