use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Same token swap")]
    SameTokenSwap,
    #[msg("Freeze authority must be None")]
    FreezeAuthorityNotNone,
    #[msg("Invalid input mint")]
    InvalidInputMint,
    #[msg("Math overflow")]
    MathOverflow,
    #[msg("Insufficient liquidity")]
    InsufficientLiquidity,
    #[msg("Invalid pool mints")]
    InvalidPoolMints,
    #[msg("Unsupported token program")]
    UnsupportedTokenProgram,
    #[msg("Token program mismatch")]
    TokenProgramMismatch,
    #[msg("Invalid mint for token program")]
    InvalidMintForTokenProgram,
    #[msg("Token addresses must be in ascending order (coin_a < coin_b)")]
    InvalidTokenOrder,
    #[msg("Pool creation failed")]
    PoolCreationFailed,
    #[msg("Invalid amplification coefficient")]
    InvalidAmplificationCoefficient,
    #[msg("Invalid fee parameter")]
    InvalidFee,
    #[msg("Pool already exists")]
    PoolAlreadyExists,
    #[msg("Native mint token 2022 is not supported")]
    UnsupportNativeMintToken2022,
    #[msg("A parameter change too large")]
    AParameterChangeTooLarge,
    #[msg("Ramp time too short")]
    RampTimeTooShort,
    #[msg("A parameter already ramping")]
    AParameterAlreadyRamping,
    #[msg("Invalid A parameter value")]
    InvalidAParameter,
    #[msg("Unauthorized admin action")]
    UnauthorizedAdmin,
    #[msg("Invalid fee receiver")]
    InvalidFeeReceiver,
    #[msg("Fee exceeds max fee")]
    FeeExceedsMaxFee,

}



#[error_code]
pub enum StableswapPoolError {
    #[msg("Invalid coin index")]
    InvalidCoinIndex,
    #[msg("Max iterations reached")]
    MaxIterationsReached,
    #[msg("Convergence not reached")]
    ConvergenceNotReached,
    #[msg("Initial Deposit requires all the coins")]
    InitialDepositRequiresAllCoins,
    #[msg("Invariant violated")]
    InvariantViolated,
    #[msg("Slippage tolerance exceeded")]
    SlippageToleranceExceeded,
    #[msg("Invalid LP mint")]
    InvalidLPMint,
    
}

#[error_code]
pub enum FactoryConfigError {
    #[msg("Invalid factory config")]
    InvalidFactoryConfig,
    #[msg("Invalid admin")]
    InvalidAdmin,
}