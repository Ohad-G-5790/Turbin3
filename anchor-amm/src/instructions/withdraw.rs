use crate::{error::AmmError, state::Config};
use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{burn, transfer, Burn, Mint, Token, TokenAccount, Transfer},
};

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    pub mint_x: Account<'info, Mint>,
    pub mint_y: Account<'info, Mint>,
    #[account(
        mut,
        seeds = [b"lp", config.key().as_ref()],
        bump = config.lp_bump
    )]
    pub mint_lp: Account<'info, Mint>,

    #[account(
        has_one = mint_x,
        has_one = mint_y,
        seeds = [b"config", config.seed.to_le_bytes().as_ref()],
        bump = config.config_bump,
    )]
    pub config: Account<'info, Config>,

    #[account(
        mut,
        associated_token::mint = mint_x,
        associated_token::authority = config
    )]
    pub vault_x: Account<'info, TokenAccount>,

    #[account(
        mut,
        associated_token::mint = mint_y,
        associated_token::authority = config
    )]
    pub vault_y: Account<'info, TokenAccount>,

    #[account(
        mut,
        associated_token::mint = mint_x,
        associated_token::authority = user
    )]
    pub user_x: Account<'info, TokenAccount>,

    #[account(
        mut,
        associated_token::mint = mint_y,
        associated_token::authority = user
    )]
    pub user_y: Account<'info, TokenAccount>,

    #[account(
    mut,
    associated_token::mint = mint_lp,
    associated_token::authority = user
)]
    pub user_lp: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

impl<'info> Withdraw<'info> {
    pub fn withdraw(&mut self, amount: u64, min_x: u64, min_y: u64) -> Result<()> {
        require!(amount != 0, AmmError::InvalidAmount);

        require!(self.mint_lp.supply > 0, AmmError::NoLiquidityInPool);
        require!(amount <= self.user_lp.amount, AmmError::InsufficientBalance);
        require!(amount <= self.mint_lp.supply, AmmError::InvalidAmount);

        let supply = self.mint_lp.supply as u128;

        let x = ((self.vault_x.amount as u128) * (amount as u128) / supply) as u64;

        let y = ((self.vault_y.amount as u128) * (amount as u128) / supply) as u64;

        require!(x >= min_x && y >= min_y, AmmError::SlippageExceeded);

        burn(
            CpiContext::new(
                self.token_program.to_account_info(),
                Burn {
                    mint: self.mint_lp.to_account_info(),
                    from: self.user_lp.to_account_info(),
                    authority: self.user.to_account_info(),
                },
            ),
            amount,
        )?;

        transfer(
            CpiContext::new(
                self.token_program.to_account_info(),
                Transfer {
                    from: self.vault_x.to_account_info(),
                    to: self.user_x.to_account_info(),
                    authority: self.config.to_account_info(),
                },
            )
            .with_signer(&[&[
                b"config",
                self.config.seed.to_le_bytes().as_ref(),
                &[self.config.config_bump],
            ]]),
            x,
        )?;

        transfer(
            CpiContext::new(
                self.token_program.to_account_info(),
                Transfer {
                    from: self.vault_y.to_account_info(),
                    to: self.user_y.to_account_info(),
                    authority: self.config.to_account_info(),
                },
            )
            .with_signer(&[&[
                b"config",
                self.config.seed.to_le_bytes().as_ref(),
                &[self.config.config_bump],
            ]]),
            y,
        )?;

        Ok(())
    }
}
