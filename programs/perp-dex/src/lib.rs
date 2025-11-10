use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, Token, TokenAccount, Transfer};
use std::convert::TryInto;

declare_id!("HRGcLo9kgKUUKLYc2g6mbSNWGq8P8fw2fAc6DNztfphw"); // This will be updated if you redeploy

// Constants for precision
const USD_PRECISION: u64 = 1_000_000; // Using 6 decimal places for USD values

// --- HELPER FUNCTION to read price from a mock-formatted account ---
fn get_price_from_account_data(price_feed_account_info: &AccountInfo) -> Result<i64> {
    let price_feed_data = price_feed_account_info.try_borrow_data()?;
    let price_slice = &price_feed_data[224..232];
    let price = i64::from_le_bytes(price_slice.try_into().unwrap());
    Ok(price)
}

#[program]
pub mod perp_dex {
    use super::*;

    pub fn initialize_market(ctx: Context<InitializeMarket>, max_leverage: u8) -> Result<()> {
        let market = &mut ctx.accounts.market;
        market.admin = *ctx.accounts.admin.key;
        market.collateral_mint = ctx.accounts.collateral_mint.key();
        market.collateral_vault = ctx.accounts.collateral_vault.key();
        market.price_feed = ctx.accounts.price_feed.key();
        market.max_leverage = max_leverage;
        market.market_seed = ctx.accounts.market_seed.key(); // Store the unique seed
        market.bump = ctx.bumps.market;
        market.vault_bump = ctx.bumps.collateral_vault;
        Ok(())
    }

    pub fn create_user_profile(ctx: Context<CreateUserProfile>) -> Result<()> {
        let user_profile = &mut ctx.accounts.user_profile;
        user_profile.user = *ctx.accounts.user.key;
        user_profile.collateral = 0;
        user_profile.position = Position::default();
        user_profile.bump = ctx.bumps.user_profile;
        Ok(())
    }

    pub fn deposit_collateral(ctx: Context<DepositCollateral>, amount: u64) -> Result<()> {
        let cpi_accounts = Transfer {
            from: ctx.accounts.user_collateral_account.to_account_info(),
            to: ctx.accounts.collateral_vault.to_account_info(),
            authority: ctx.accounts.user.to_account_info(),
        };
        let cpi_program = ctx.accounts.token_program.to_account_info();
        let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);
        token::transfer(cpi_ctx, amount)?;
        ctx.accounts.user_profile.collateral += amount;
        Ok(())
    }

    pub fn withdraw_collateral(ctx: Context<WithdrawCollateral>, amount: u64) -> Result<()> {
        require!(
            ctx.accounts.user_profile.position.size == 0,
            ErrorCode::PositionIsActive
        );
        require!(
            ctx.accounts.user_profile.collateral >= amount,
            ErrorCode::InsufficientCollateral
        );

        let market_seeds = &[
            b"market".as_ref(),
            ctx.accounts.market_seed.key.as_ref(),
            &[ctx.accounts.market.bump],
        ];
        let signer = &[&market_seeds[..]];

        let cpi_accounts = Transfer {
            from: ctx.accounts.collateral_vault.to_account_info(),
            to: ctx.accounts.user_collateral_account.to_account_info(),
            authority: ctx.accounts.market.to_account_info(),
        };
        let cpi_program = ctx.accounts.token_program.to_account_info();
        let cpi_ctx = CpiContext::new_with_signer(cpi_program, cpi_accounts, signer);
        token::transfer(cpi_ctx, amount)?;
        ctx.accounts.user_profile.collateral -= amount;
        Ok(())
    }

    pub fn open_position(
        ctx: Context<OpenPosition>,
        is_long: bool,
        size: u64,
        leverage: u8,
    ) -> Result<()> {
        let user_profile = &mut ctx.accounts.user_profile;
        let market = &ctx.accounts.market;

        require!(user_profile.position.size == 0, ErrorCode::PositionAlreadyOpen);
        require!(leverage > 0 && leverage <= market.max_leverage, ErrorCode::MaxLeverageExceeded);

        let required_collateral = size.checked_mul(USD_PRECISION).unwrap()
            .checked_div(leverage as u64).unwrap();
        
        require!(user_profile.collateral >= required_collateral, ErrorCode::InsufficientCollateral);

        let current_price = get_price_from_account_data(&ctx.accounts.price_feed)?;

        user_profile.collateral -= required_collateral;
        user_profile.position = Position {
            is_long,
            size,
            entry_price: current_price as u64,
            collateral: required_collateral,
        };
        
        Ok(())
    }

    pub fn close_position(ctx: Context<ClosePosition>) -> Result<()> {
        let user_profile = &mut ctx.accounts.user_profile;
        require!(user_profile.position.size > 0, ErrorCode::NoPositionToClose);

        let exit_price = get_price_from_account_data(&ctx.accounts.price_feed)?;
        let position = &user_profile.position;
        let entry_price = position.entry_price as i64;
        
        let price_diff = exit_price.checked_sub(entry_price).unwrap();
        let position_size_i128 = position.size as i128;

        let pnl = position_size_i128
            .checked_mul(price_diff as i128).unwrap()
            .checked_div(entry_price as i128).unwrap();
        
        let final_pnl = if position.is_long { pnl } else { -pnl };

        let initial_collateral = position.collateral as i128;
        let final_collateral = initial_collateral.checked_add(final_pnl).unwrap();

        if final_collateral > 0 {
             user_profile.collateral += final_collateral as u64;
        }

        user_profile.position = Position::default();
        Ok(())
    }

    pub fn set_mock_price(ctx: Context<SetMockPrice>, price: i64, exponent: i32) -> Result<()> {
        let price_feed_account_info = &ctx.accounts.price_feed;
        let mut data = price_feed_account_info.try_borrow_mut_data()?;
        let price_slice = &mut data[224..232];
        price_slice.copy_from_slice(&price.to_le_bytes());
        let expo_slice = &mut data[220..224];
        expo_slice.copy_from_slice(&exponent.to_le_bytes());
        Ok(())
    }
}

// ========== ACCOUNTS & STRUCTS ==========

#[account]
pub struct Market {
    pub admin: Pubkey,
    pub collateral_mint: Pubkey,
    pub collateral_vault: Pubkey,
    pub price_feed: Pubkey,
    pub max_leverage: u8,
    pub market_seed: Pubkey, // The unique seed for this market instance
    pub bump: u8,
    pub vault_bump: u8,
}

#[account]
pub struct UserProfile {
    pub user: Pubkey,
    pub collateral: u64,
    pub position: Position,
    pub bump: u8,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, Default, Debug)]
pub struct Position {
    pub is_long: bool,
    pub size: u64,
    pub entry_price: u64,
    pub collateral: u64,
}

// ========== INSTRUCTION CONTEXTS ==========

#[derive(Accounts)]
pub struct InitializeMarket<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    /// CHECK: A unique, empty account used as a one-time seed.
    pub market_seed: AccountInfo<'info>,
    #[account(
        init,
        payer = admin,
        space = 8 + 32 + 32 + 32 + 32 + 1 + 32 + 1 + 1, // Space for new market_seed pubkey
        seeds = [b"market", market_seed.key().as_ref()],
        bump
    )]
    pub market: Account<'info, Market>,
    pub collateral_mint: Account<'info, Mint>,
    #[account(
        init,
        payer = admin,
        seeds = [b"collateral_vault", market_seed.key().as_ref()],
        bump,
        token::mint = collateral_mint,
        token::authority = market
    )]
    pub collateral_vault: Account<'info, TokenAccount>,
    /// CHECK: This is our mock price feed account.
    pub price_feed: AccountInfo<'info>,
    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct CreateUserProfile<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    #[account(
        init,
        payer = user,
        space = 8 + 32 + 8 + (1 + 8 + 8 + 8) + 1,
        seeds = [b"user_profile", user.key().as_ref()],
        bump
    )]
    pub user_profile: Account<'info, UserProfile>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct DepositCollateral<'info> {
    pub user: Signer<'info>,
    #[account(mut, has_one = user)]
    pub user_profile: Account<'info, UserProfile>,
    #[account(mut)]
    pub user_collateral_account: Account<'info, TokenAccount>,
    /// CHECK: The unique seed for the market we are depositing into.
    pub market_seed: AccountInfo<'info>,
    #[account(seeds = [b"market", market_seed.key().as_ref()], bump = market.bump)]
    pub market: Account<'info, Market>,
    #[account(mut, seeds = [b"collateral_vault", market_seed.key().as_ref()], bump = market.vault_bump)]
    pub collateral_vault: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct WithdrawCollateral<'info> {
    pub user: Signer<'info>,
    #[account(mut, has_one = user)]
    pub user_profile: Account<'info, UserProfile>,
    #[account(mut)]
    pub user_collateral_account: Account<'info, TokenAccount>,
    /// CHECK: The unique seed for the market.
    pub market_seed: AccountInfo<'info>,
    #[account(seeds = [b"market", market_seed.key().as_ref()], bump = market.bump)]
    pub market: Account<'info, Market>,
    #[account(mut, seeds = [b"collateral_vault", market_seed.key().as_ref()], bump = market.vault_bump)]
    pub collateral_vault: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct OpenPosition<'info> {
    pub user: Signer<'info>,
    #[account(mut, has_one = user)]
    pub user_profile: Account<'info, UserProfile>,
    /// CHECK: The unique seed for the market.
    pub market_seed: AccountInfo<'info>,
    #[account(seeds = [b"market", market_seed.key().as_ref()], bump = market.bump)]
    pub market: Account<'info, Market>,
    #[account(constraint = price_feed.key() == market.price_feed @ ErrorCode::InvalidPriceFeed)]
     /// CHECK: This is our mock price feed account.
    pub price_feed: AccountInfo<'info>,
}

#[derive(Accounts)]
pub struct ClosePosition<'info> {
    pub user: Signer<'info>,
    #[account(mut, has_one = user)]
    pub user_profile: Account<'info, UserProfile>,
    /// CHECK: The unique seed for the market.
    pub market_seed: AccountInfo<'info>,
    #[account(seeds = [b"market", market_seed.key().as_ref()], bump = market.bump)]
    pub market: Account<'info, Market>,
    #[account(constraint = price_feed.key() == market.price_feed @ ErrorCode::InvalidPriceFeed)]
     /// CHECK: This is our mock price feed account.
    pub price_feed: AccountInfo<'info>,
}

#[derive(Accounts)]
pub struct SetMockPrice<'info> {
    #[account(mut)]
    /// CHECK: This is the mock account we are writing data into.
    pub price_feed: AccountInfo<'info>,
}

// ========== ERRORS ==========
#[error_code]
pub enum ErrorCode {
    #[msg("A position is already open.")]
    PositionAlreadyOpen,
    #[msg("No open position to close.")]
    NoPositionToClose,
    #[msg("Insufficient collateral.")]
    InsufficientCollateral,
    #[msg("Leverage exceeds maximum allowed.")]
    MaxLeverageExceeded,
    #[msg("Cannot withdraw while a position is active.")]
    PositionIsActive,
    #[msg("The provided price feed is not the one stored in the market.")]
    InvalidPriceFeed,
}