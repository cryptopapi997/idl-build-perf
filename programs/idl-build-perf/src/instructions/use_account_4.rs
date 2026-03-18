use anchor_lang::prelude::*;
use crate::state::Account4;

#[derive(Accounts)]
pub struct UseAccount4<'info> {
    #[account(mut)]
    pub account: Account<'info, Account4>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount4>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
