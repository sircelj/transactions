use std::{collections::HashMap, io};

use csv::{ReaderBuilder, Trim};

use crate::{
    parsing::{InputRecord, OutputRecord},
    transactions::ClientTally,
};

mod parsing;
pub mod transactions;

fn main() {
    let path = std::env::args().nth(1).expect("No CSV file given.");

    let mut reader = ReaderBuilder::new()
        .comment(Some(b'#'))
        .flexible(true)
        .trim(Trim::All)
        .from_path(path)
        .expect("Error opening file.");

    let mut clients: HashMap<u16, ClientTally> = HashMap::new();

    for result in reader.deserialize::<InputRecord>() {
        let Ok(record) = result else {
            continue;
        };

        let Ok((client, tx, transaction)) = record.parse() else {
            continue;
        };

        let tally = clients.entry(client).or_default();

        _ = tally.apply(tx, transaction);
    }

    let mut writer = csv::Writer::from_writer(io::stdout());

    for (client, tally) in clients {
        writer.serialize(OutputRecord::new(client, &tally)).unwrap();
    }
}
