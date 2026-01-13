#[derive(Debug)]
struct Account {
    balance: i32
}


fn main() {
    let mut accounts: Vec<Account> = vec![
        Account { balance: 0 },
        Account { balance: 0 }
    ];

    match accounts.first_mut() {
        Option::Some(account_ref) => {
            account_ref.balance=20;
        }
        Option::None => {
            println!("No value exists!")
        }
    }

    println!("{:#?}", accounts);
}
