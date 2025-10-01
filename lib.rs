#![cfg_attr(not(feature = "std"), no_std, no_main)]

#[ink::contract]
mod simple_token {
    use ink::storage::Mapping;

    #[ink(storage)]
    pub struct SimpleToken {
        balances: Mapping<AccountId, Balance>,
        owner: AccountId,
        total_supply: Balance,
    }

    #[ink(event)]
    pub struct Minted {
        #[ink(topic)]
        to: AccountId,
        amount: Balance,
    }

    #[ink(event)]
    pub struct Transferred {
        #[ink(topic)]
        from: Option<AccountId>,
        #[ink(topic)]
        to: Option<AccountId>,
        amount: Balance,
    }

    #[derive(Debug, PartialEq, Eq)]
    #[ink::scale_derive(Encode, Decode, TypeInfo)]
    pub enum Error {
        InsufficientBalance,
        Overflow,
        Unauthorized,
    }

    pub type Result<T> = core::result::Result<T, Error>;

    impl Default for SimpleToken {
        fn default() -> Self {
            Self::new()
        }
    }

    impl SimpleToken {
        #[ink(constructor)]
        pub fn new() -> Self {
            let caller = Self::env().caller();
            Self {
                balances: Mapping::default(),
                owner: caller,
                total_supply: 0,
            }
        }

        #[ink(message)]
        pub fn mint(&mut self, to: AccountId, amount: Balance) -> Result<()> {
            let caller = self.env().caller();
            if caller != self.owner {
                return Err(Error::Unauthorized);
            }

            let current = self.balances.get(to).unwrap_or(0);
            let new_balance = current
                .checked_add(amount)
                .ok_or(Error::Overflow)?;
            
            self.balances.insert(to, &new_balance);
            
            self.total_supply = self.total_supply
                .checked_add(amount)
                .ok_or(Error::Overflow)?;

            self.env().emit_event(Minted { to, amount });
            Ok(())
        }

        #[ink(message)]
        pub fn balance_of(&self, account: AccountId) -> Balance {
            self.balances.get(account).unwrap_or(0)
        }

        #[ink(message)]
        pub fn transfer(&mut self, to: AccountId, amount: Balance) -> Result<()> {
            let from = self.env().caller();
            self.transfer_from_to(&from, &to, amount)?;
            Ok(())
        }

        #[ink(message)]
        pub fn total_supply(&self) -> Balance {
            self.total_supply
        }

        #[ink(message)]
        pub fn owner(&self) -> AccountId {
            self.owner
        }

        fn transfer_from_to(
            &mut self,
            from: &AccountId,
            to: &AccountId,
            amount: Balance,
        ) -> Result<()> {
            let from_balance = self.balances.get(from).unwrap_or(0);
            if from_balance < amount {
                return Err(Error::InsufficientBalance);
            }

            let new_from_balance = from_balance
                .checked_sub(amount)
                .ok_or(Error::InsufficientBalance)?;
            self.balances.insert(from, &new_from_balance);

            let to_balance = self.balances.get(to).unwrap_or(0);
            let new_to_balance = to_balance
                .checked_add(amount)
                .ok_or(Error::Overflow)?;
            self.balances.insert(to, &new_to_balance);

            self.env().emit_event(Transferred {
                from: Some(*from),
                to: Some(*to),
                amount,
            });

            Ok(())
        }
    }

}