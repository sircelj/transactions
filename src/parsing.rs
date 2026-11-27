use serde::{Deserialize, Serialize};

use crate::transactions::{ClientTally, Transaction};

#[derive(Debug, Deserialize)]
pub struct InputRecord {
    #[serde(rename = "type")]
    record_type: RecordType,
    client: u16,
    tx: u32,
    amount: Option<f64>,
}

impl InputRecord {
    pub fn parse(self) -> Result<(u16, u32, Transaction), String> {
        let client = self.client;
        let tx = self.tx;
        let transaction = match (self.record_type, self.amount) {
            (RecordType::Deposit, Some(amount)) => Transaction::deposit(amount),
            (RecordType::Withdrawal, Some(amount)) => Transaction::withdrawal(amount),
            (RecordType::Dispute, _) => Transaction::Dispute,
            (RecordType::Resolve, _) => Transaction::Resolve,
            (RecordType::Chargeback, _) => Transaction::Chargeback,
            (RecordType::Deposit | RecordType::Withdrawal, None) => {
                return Err("Missing amount".to_string());
            }
        };
        Ok((client, tx, transaction))
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RecordType {
    Deposit,
    Withdrawal,
    Dispute,
    Resolve,
    Chargeback,
}

#[derive(Debug, Serialize)]
pub struct OutputRecord {
    client: u16,
    available: f64,
    held: f64,
    total: f64,
    locked: bool,
}

impl OutputRecord {
    pub fn new(client: u16, tally: &ClientTally) -> OutputRecord {
        OutputRecord {
            client,
            available: tally.available(),
            held: tally.held(),
            total: tally.total(),
            locked: tally.locked,
        }
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case("0.0001", 0.0001, 1)]
    #[case("-0.0001", -0.0001, -1)]
    #[case("0.0", 0.0, 0)]
    #[case("1.2345", 1.2345, 12_345)]
    #[test]
    fn input_parse(#[case] csv_amount: &str, #[case] float_amount: f64, #[case] int_amount: i64) {
        let csv_row = format!("deposit,42,7,{csv_amount}\n");
        let mut reader = csv::ReaderBuilder::new()
            .has_headers(false)
            .from_reader(csv_row.as_bytes());

        let record = reader.deserialize::<InputRecord>().next().unwrap().unwrap();

        assert!(matches!(record.record_type, RecordType::Deposit));
        assert_eq!(record.client, 42);
        assert_eq!(record.tx, 7);
        assert_eq!(record.amount, Some(float_amount));

        let (client, tx, transaction) = record.parse().expect("record should parse");
        assert_eq!(client, 42);
        assert_eq!(tx, 7);

        let Transaction::Deposit(a) = transaction else {
            panic!()
        };
        assert_eq!(a, int_amount);
    }

    #[test]
    fn output() {
        let mut writer = csv::Writer::from_writer(vec![]);

        let mut tally = ClientTally::empty();
        tally.apply(1, Transaction::deposit(0.0001)).unwrap();
        tally.apply(2, Transaction::deposit(0.0002)).unwrap();
        tally.apply(2, Transaction::Dispute).unwrap();

        writer.serialize(OutputRecord::new(1, &tally)).unwrap();

        let data = String::from_utf8(writer.into_inner().unwrap()).unwrap();

        assert_eq!(
            data,
            "client,available,held,total,locked\n1,0.0001,0.0002,0.0003,false\n"
        )
    }
}
