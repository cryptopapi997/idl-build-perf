use anchor_lang::prelude::*;
use crate::state::Account36;

#[derive(Accounts)]
pub struct UseAccount36<'info> {
    #[account(mut)]
    pub account: Account<'info, Account36>,
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<UseAccount36>) -> Result<()> {
    ctx.accounts.account.counter += 1;
    Ok(())
}
