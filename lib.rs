#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, Vec, token};

// Tương đương với enum mapping trong Solidity
#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    // Để lưu Bill hiện tại
    Bill,
    // Để lưu debts của từng người: mapping(address => uint256)
    Debt(Address),
}

// Tương đương với struct Bill trong Solidity
#[contracttype]
#[derive(Clone)]
pub struct Bill {
    pub payer: Address,
    pub amount_per: i128,
    pub token: Address, // Cần địa chỉ Token (như USDC hoặc native XLM) trên Stellar
}

#[contract]
pub struct SplitBillContract;

#[contractimpl]
impl SplitBillContract {
    // 1. Hàm tạo hóa đơn
    // Vì Stellar không có msg.sender ẩn ngầm, ta phải truyền vào người gọi (payer) 
    // và dùng require_auth() để chứng thực.
    pub fn create_bill(
        env: Env,
        payer: Address,
        token: Address,
        friends: Vec<Address>,
        total_amount: i128,
    ) {
        // Tương đương msg.sender thực thi giao dịch
        payer.require_auth();

        let friends_len = friends.len() as i128;
        if friends_len == 0 {
            panic!("Phai co it nhat 1 nguoi ban");
        }

        let share = total_amount / friends_len;

        let bill = Bill {
            payer: payer.clone(),
            amount_per: share,
            token,
        };

        // Ghi Bill vào storage (tương đương currentBill = Bill(...))
        env.storage().instance().set(&DataKey::Bill, &bill);

        // Ghi nợ cho từng người (tương đương vòng for debts[friends[i]] = share)
        for friend in friends.into_iter() {
            env.storage().instance().set(&DataKey::Debt(friend), &share);
        }
    }

    // 2. Hàm trả nợ
    pub fn pay_bill(env: Env, debtor: Address) {
        // Tương đương debtor chính là msg.sender đang thực hiện giao dịch
        debtor.require_auth();

        let amount_owed: i128 = env.storage().instance().get(&DataKey::Debt(debtor.clone())).unwrap_or(0);
        if amount_owed <= 0 {
            panic!("Ban khong co no de tra");
        }

        // Lấy thông tin Bill để lấy địa chỉ Payer và Token
        let bill: Bill = env.storage().instance().get(&DataKey::Bill).unwrap();

        // Trên Stellar, không có msg.value. 
        // Thay vào đó ta gọi Token Contract (chẳng hạn USDC) để chuyển tiền từ debtor sang payer
        let client = token::Client::new(&env, &bill.token);
        client.transfer(&debtor, &bill.payer, &amount_owed);

        // Xóa nợ
        env.storage().instance().set(&DataKey::Debt(debtor), &0_i128);
    }

    // 3. Hàm kiểm tra nợ
    pub fn get_my_debt(env: Env, debtor: Address) -> i128 {
        env.storage().instance().get(&DataKey::Debt(debtor)).unwrap_or(0)
    }
}

