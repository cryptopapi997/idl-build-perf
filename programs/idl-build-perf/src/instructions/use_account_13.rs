use anchor_lang::prelude::*;
use crate::state::Account13;

#[derive(Accounts)]
pub struct UseAccount13<'info> {
    #[account(mut)]
    pub account: Account<'info, Account13>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount13>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
