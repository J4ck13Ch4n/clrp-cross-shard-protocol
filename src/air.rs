use p3_air::{Air, AirBuilder, BaseAir};
// use p3_field::Field; 
use p3_matrix::Matrix;

// Cols layout:
const COLS: usize = 5;
const IDX_IS_VALID: usize = 0;
const IDX_OLD_BALANCE: usize = 1;
const IDX_AMOUNT: usize = 2;
const IDX_NEW_BALANCE: usize = 3;
const IDX_ABORT_FLAG: usize = 4;

pub struct CLRPAir;

impl<F> BaseAir<F> for CLRPAir {
    fn width(&self) -> usize {
        COLS
    }
}

impl<AB: AirBuilder> Air<AB> for CLRPAir {
    fn eval(&self, builder: &mut AB) {
        let main = builder.main();
        let local = &*main.row_slice(0).unwrap(); 

        // Variables
        let is_valid = local[IDX_IS_VALID].clone(); // 1 if proof is valid context (usually always 1 for base trace)
        let old_balance = local[IDX_OLD_BALANCE].clone();
        let amount = local[IDX_AMOUNT].clone();
        let new_balance = local[IDX_NEW_BALANCE].clone();
        let abort_flag = local[IDX_ABORT_FLAG].clone();

        // 1. Boolean Checks
        // abort_flag must be 0 or 1
        builder.assert_zero(abort_flag.clone() * (abort_flag.clone() - AB::Expr::from_canonical_u8(1)));

        // 2. The Abort Gate Logic (Combined Constraint)
        // If abort_flag == 0: new_balance = old_balance - amount (Normal Send)
        // If abort_flag == 1: new_balance = old_balance (Rollback/Retain)
        
        let term_normal = old_balance.clone() - amount - new_balance.clone();
        let term_abort = old_balance - new_balance;

        // Constraint: (1 - abort) * term_normal + abort * term_abort == 0
        let one = AB::Expr::from_canonical_u8(1);
        builder.assert_zero(
            (one - abort_flag.clone()) * term_normal + abort_flag * term_abort
        );
    }
}
