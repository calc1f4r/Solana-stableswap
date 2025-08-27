use anchor_lang::prelude::*;

use crate::constants::MAX_COINS;
use crate::errors::StableswapPoolError;
#[account]
#[derive(InitSpace)]
pub struct StableswapPool {
    /// Number of coins in the pool
    pub n_coins: u8,
    
    /// Precision multiplier for calculations
    pub precision: u64,
        
    /// alification coefficient precision
    pub a_precision: u64,
    
    /// Bump seed for PDA
    pub bump: u8,
    
    /// Array of token mint addresses (fixed size for Anchor compatibility)
    pub coins: [Pubkey; MAX_COINS as usize],
    
    /// LP token mint address
    pub lp_mint: Pubkey,

    // Imbalance fees 
    pub fee: u128,
    // pub fee_denominator: u128,
    pub fee_denominator: u128,
    
    /// Token balances in the pool
    pub balances: [u128; MAX_COINS as usize],
        
    /// Initial alification coefficient
    pub initial_a: u128,
    
    /// Future alification coefficient
    pub future_a: u128,
    
    /// Timesta when A change was initiated
    pub initial_a_time: u64,
    
    /// Timesta when A change will complete
    pub future_a_time: u64,
        
    /// Rate multipliers for each coin
    pub rate_multipliers: [u128; MAX_COINS as usize],
    

}

impl StableswapPool {
    /// Compute the StableSwap invariant D for current balances and alification
    /// Translated from Curve's get_D
    pub fn get_d(&self, xp: &[u128], a: u128) -> Result<u128> {
        let mut s: u128 = 0;
        for x in xp{
            s = s + x;
        }
        if s == 0{
            return Ok(0);
        }
        let mut d = s;
        let ann = a * self.n_coins as u128;
        for _i in 0..255u16{
            let d_p = d * d / xp[0] * d / xp[1] / (self.n_coins as u128).pow(self.n_coins as u32);
            let dprev = d;
            d = (ann * s / self.a_precision as u128 + d_p * self.n_coins as u128) * d / ((ann - self.a_precision as u128) * d / self.a_precision as u128 + (self.n_coins as u128 + 1) * d_p);
            if d > dprev{
                if d - dprev <= 1{
                    return Ok(d);
                }
            }
            else if dprev - d <= 1{
                return Ok(d);
            }
        }
        Err(StableswapPoolError::MaxIterationsReached.into())
    }


    pub fn get_d_mem(&self, rates: &[u128], balances: &[u128], a: u128) -> Result<u128> {
        let xp = self.xp_mem(rates, balances)?;
        self.get_d(&xp, a)
    }

    /// Compute y given D by reducing invariant for index i
    /// Translated from Curve's get_y_D
    pub fn get_y_d(&self, a:u128, i: usize, xp: &[u128], d: u128) -> Result<u128> {
        let n_coins = self.n_coins as usize;
         // i> 0 assered because of usize data type
        assert!(i < n_coins);

        let n_coins_u128 = self.n_coins as u128;
        let a_precision: u128 = self.a_precision as u128;

        let mut s: u128 = 0;
        let mut _x=0;
        let mut y_prev: u128;
        let mut c: u128 = d;
        let ann: u128 = a * n_coins_u128;

        for _i in 0..n_coins{
            if _i != i{
                _x = xp[_i];
            }
            else{
                continue;
            }
            s = s + _x;
            c = c * d / (_x * n_coins_u128);
        }

        let c = c * d * a_precision / (ann * n_coins_u128);
        let  b = s + d * a_precision / ann;
        let mut y = d;

        for _iter in 0..255u16{
            y_prev = y;
            y = (y*y + c) / (2 * y + b - d);
            if y > y_prev{
                if y - y_prev <= 1{
                    return Ok(y);
                }
            }
            else if y_prev - y <= 1{
                return Ok(y);
            }   
        }

        Err(StableswapPoolError::MaxIterationsReached.into())
    }
    /// Calculate x\[j] if one makes x\[i] = x
    ///
    /// Done by solving quadratic equation iteratively.
    ///
    /// # Arguments
    ///
    /// * `i` - index of coin variable changed
    /// * `j` - index of coin variable to solve for
    /// * `x` - new value of coin i
    /// * `xp` - list of coin balances
    /// * `a` - alification coefficient
    /// * `d` - hint for D value, if 0 will be computed
    pub fn get_y(&self, i: u128, j: u128, x: u128, xp: &[u128], a: u128, d: u128) -> Result<u128> {
        assert!(i != j );
        assert!(i < self.n_coins as u128 && j < self.n_coins as u128);

        let a_precision: u128 = self.a_precision as u128;
        let n_coins_u128 = self.n_coins as u128;


        let mut d = d;
        let a = a;
        // Determine D: use hint if non-zero, otherwise compute
         if d == 0 {
            let a = self.a()?;
            d = self.get_d(xp, a)?;
        }

        // Prepare S_ and c using provided x for index i and current balances for others except j
        let mut s: u128 = 0;
        let mut _x: u128 = 0;
        let mut y_prev: u128;
        let mut c: u128 = d;
        let ann: u128 = a * n_coins_u128;

      for _i in 0..self.n_coins as u128{
        if _i == i{
            _x = x;
        }
        else if _i != j{
            _x = xp[_i as usize];
        }
        else{
            continue;
        }
        s = s + _x;
        c = c * d / (_x * n_coins_u128);
      }

        c = c * d * a_precision / (ann * n_coins_u128);
        let b = s + d * a_precision / ann;
        let mut y = d;

        for _iter in 0..255u16{
            y_prev = y;
            y = (y*y + c) / (2 * y + b - d);
            if y > y_prev{
                if y - y_prev <= 1{
                    return Ok(y);
                }
            }
            else if y_prev - y <= 1{
                return Ok(y);
            }
        }

        Err(StableswapPoolError::MaxIterationsReached.into())
    }
    /// Compute xp in-memory from provided rates and balances
    /// Equivalent to Curve's _xp_mem: xp[i] = balances[i] * rates[i] / PRECISION
    pub fn xp_mem(&self, rates: &[u128], balances: &[u128]) -> Result<Vec<u128>> {
        // Validate input array lengths
        let n_coins = self.n_coins as usize;
        
        let mut result: Vec<u128> = Vec::with_capacity(n_coins);
        for i in 0..n_coins {
            let xp_value = rates[i] * balances[i] / self.precision as u128;
            result.push(xp_value);
        }
        Ok(result)
    }

    /// Calculate the current amplification coefficient with ramping
    pub fn a(&self) -> Result<u128> {
        let clock = Clock::get()?;
        let current_time = clock.unix_timestamp as u64;
        
        let t1: u64 = self.future_a_time;
        let a1: u128 = self.future_a;

        if current_time < t1 {
            let a0: u128 = self.initial_a;
            let t0: u64 = self.initial_a_time;
            
            // Expressions in u128 cannot have negative numbers, thus "if"
            if a1 > a0 {
                return Ok(a0 + (a1 - a0) * (current_time - t0) as u128 / (t1 - t0) as u128);
            } else {
                return Ok(a0 - (a0 - a1) * (current_time - t0) as u128 / (t1 - t0) as u128);
            }
        } else {
            // when t1 == 0 or block_timestamp >= t1
            return Ok(a1);
        }
    }
}

#[derive(AnchorSerialize, AnchorDeserialize)]
pub struct StableswapPoolArgs {
    pub a: u128,
    pub fee: u128,
    pub fee_denominator: u128,
    pub admin_fee: u128,
    pub a_precision: u64,
    pub rate_multipliers: [u128; MAX_COINS as usize],
    pub precision: u64,
}