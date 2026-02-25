use anchor_lang::prelude::*;

declare_id!("FeSQPAVvaFmv9Ng3FUzTQnkVqRp46QFCCYKZEvhZioTV");

#[program]
pub mod prueba_solana {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
