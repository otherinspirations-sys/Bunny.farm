use anchor_lang::prelude::*;

declare_id!("11111111111111111111111111111111");

#[program]
pub mod bunny_staking {
    use super::*;

    pub fn initialize(_ctx: Context<Initialize>) -> Result<()> {
        msg!("Bunny Farm initialized");
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    pub authority: Signer<'info>,
}
