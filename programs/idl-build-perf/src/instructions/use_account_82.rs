use anchor_lang::prelude::*;
use crate::state::Account82;

#[derive(Accounts)]
pub struct UseAccount82<'info> {
    #[account(mut)]
    pub account: Account<'info, Account82>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount82>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
