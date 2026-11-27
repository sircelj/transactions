# Transactions

Run the application with

```bash
cargo run -- transactions.csv > accounts.csv
```

## Floating point precision

I decided to convert arithmetic using integers, where each input was multiplied with 10^4 and cast as an integer. This removed any floating point errors when adding and subtracting. An easy implementation that relies on the "only additions and subtractions" aspect of the assignment.

## Transaction history (Efficiency)

I opted for a `TransactionBuffer` along which we can dispute transactions. This is a heuristic approach towards disputes which makes sure we don't have to store the whole series of transactions in memory but only keep a sufficiently sized history.

In practice a time based window would be better suited and explainable to the customer, but we aren't operating with timestamps.

## Disputing withdrawals

The instructions aren't clear whether we can dispute a withdrawal, however I still decided to cover this use case. A case of theft can be quite common, and a disputed withdrawal can address this.

In this case, the withdrawal amount is held and either removed after a resolve, or added back to available after a chargeback.

Also, even though the total amount increases after the dispute, the available funds don't and the account can't operate with the held funds.

## Frozen accounts

This was not specifically mentioned, but a frozen account doesn't accept any further transactions.

In case of a withdrawal chargeback, this freeze also makes sense since you don't want the bad actor to perform any further withdrawals.

## Negative available funds

I opted to allow negative available funds after a dispute, mostly because of these references online: [Checkout], [Stripe].

## Testing

I relied on unit testing and created a sample file [`transactions.csv`](transactions.csv) which produces:

```csv
client,available,held,total,locked
1,-4.0,0.0,-4.0,true
2,9.0,0.0,9.0,false
3,6.0,0.0,6.0,false
4,14.0,0.0,14.0,true
```

Run the unit tests with `cargo test`.

## AI usage

I used AI to research the payment terminology and transaction concepts, make small code changes, and review the code for correctness and readability.

[Checkout]: https://support.checkout.com/hc/en-us/articles/25574851882770-Why-is-my-Available-balance-negative
[Stripe]: https://support.stripe.com/questions/fix-the-negative-balance-on-your-account
