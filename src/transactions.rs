use ringmap::RingMap;

const BUFFER_SIZE: usize = 1000;
const AMOUNT_SCALE: f64 = 10_000.0;

pub enum Transaction {
    Deposit(i64),
    Withdrawal(i64),
    Dispute,
    Resolve,
    Chargeback,
}

impl Transaction {
    pub fn deposit(amount: f64) -> Self {
        Self::Deposit((amount * AMOUNT_SCALE).round() as i64)
    }

    pub fn withdrawal(amount: f64) -> Self {
        Self::Withdrawal((amount * AMOUNT_SCALE).round() as i64)
    }
}

enum StoredTransactionType {
    Deposit { amount: i64 },
    Withdrawal { amount: i64 },
}

struct StoredTransaction {
    transaction_type: StoredTransactionType,
    disputed: bool,
}

type TransactionBuffer = RingMap<u32, StoredTransaction>;

pub struct ClientTally {
    available: i64,
    held: i64,
    pub locked: bool,
    buffer: TransactionBuffer,
}

impl Default for ClientTally {
    fn default() -> Self {
        Self::empty()
    }
}

impl ClientTally {
    pub fn empty() -> Self {
        Self {
            available: 0,
            held: 0,
            locked: false,
            buffer: TransactionBuffer::with_capacity(BUFFER_SIZE),
        }
    }

    pub fn available(&self) -> f64 {
        self.available as f64 / AMOUNT_SCALE
    }

    pub fn held(&self) -> f64 {
        self.held as f64 / AMOUNT_SCALE
    }

    pub fn total(&self) -> f64 {
        (self.available + self.held) as f64 / AMOUNT_SCALE
    }

    pub fn apply(&mut self, tx: u32, transaction: Transaction) -> Result<(), String> {
        if self.locked {
            return Err("Locked".to_string());
        }

        match transaction {
            Transaction::Deposit(amount) => self.deposit(tx, amount),
            Transaction::Withdrawal(amount) => self.withdrawal(tx, amount),
            Transaction::Dispute => self.dispute(tx),
            Transaction::Resolve => self.resolve(tx),
            Transaction::Chargeback => self.chargeback(tx),
        }
    }

    fn deposit(&mut self, tx: u32, amount: i64) -> Result<(), String> {
        self.available += amount;

        if self.buffer.len() == BUFFER_SIZE {
            self.buffer.pop_front();
        }

        self.buffer.insert(
            tx,
            StoredTransaction {
                transaction_type: StoredTransactionType::Deposit { amount },
                disputed: false,
            },
        );
        Ok(())
    }

    fn withdrawal(&mut self, tx: u32, amount: i64) -> Result<(), String> {
        if self.available < amount {
            return Err("Insufficient funds".to_string());
        }

        self.available -= amount;

        if self.buffer.len() == BUFFER_SIZE {
            self.buffer.pop_front();
        }

        self.buffer.insert(
            tx,
            StoredTransaction {
                transaction_type: StoredTransactionType::Withdrawal { amount },
                disputed: false,
            },
        );
        Ok(())
    }

    fn dispute(&mut self, tx: u32) -> Result<(), String> {
        let Some(t) = self.buffer.get_mut(&tx) else {
            return Err("Transaction not found".to_string());
        };

        if t.disputed {
            return Err("Transaction already disputed".to_string());
        }

        match t.transaction_type {
            StoredTransactionType::Deposit { amount } => {
                self.available -= amount;
                self.held += amount;
            }
            StoredTransactionType::Withdrawal { amount } => {
                self.held += amount;
            }
        }

        t.disputed = true;

        Ok(())
    }

    fn resolve(&mut self, tx: u32) -> Result<(), String> {
        let Some(t) = self.buffer.get_mut(&tx) else {
            return Err("Transaction not found".to_string());
        };

        if !t.disputed {
            return Err("Transaction is not disputed".to_string());
        }

        match t.transaction_type {
            StoredTransactionType::Deposit { amount } => {
                self.available += amount;
                self.held -= amount;
            }
            StoredTransactionType::Withdrawal { amount } => {
                self.held -= amount;
            }
        }

        t.disputed = false;

        Ok(())
    }

    fn chargeback(&mut self, tx: u32) -> Result<(), String> {
        let Some(t) = self.buffer.get(&tx) else {
            return Err("Transaction not found".to_string());
        };

        if !t.disputed {
            return Err("Transaction is not disputed".to_string());
        }

        match t.transaction_type {
            StoredTransactionType::Deposit { amount } => {
                self.held -= amount;
            }
            StoredTransactionType::Withdrawal { amount } => {
                self.available += amount;
                self.held -= amount;
            }
        }

        self.locked = true;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounding_error() {
        const REPEATS: u32 = 1_000_000;

        let mut tally = ClientTally::empty();

        for i in 0..REPEATS {
            tally.apply(i, Transaction::deposit(1.1)).unwrap();
        }

        for i in REPEATS..2 * REPEATS {
            tally.apply(i, Transaction::withdrawal(1.1)).unwrap();
        }

        assert_eq!(tally.available(), 0.0);
        assert_eq!(tally.held(), 0.0);
    }

    #[test]
    fn float_to_fixed_point() {
        assert!(matches!(
            Transaction::deposit(1.1),
            Transaction::Deposit(11_000)
        ));
        assert!(matches!(
            Transaction::withdrawal(1.2345),
            Transaction::Withdrawal(12_345)
        ));
    }
}
