#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Symbol, String, Address, symbol_short};

// Structure to store warranty information
#[contracttype]
#[derive(Clone)]
pub struct Warranty {
    pub product_id: u64,
    pub product_name: String,
    pub owner: Address,
    pub issue_date: u64,
    pub expiry_date: u64,
    pub is_active: bool,
}

// Mapping product_id to Warranty
#[contracttype]
pub enum WarrantyBook {
    Warranty(u64)
}

// Counter for generating unique warranty IDs
const WARRANTY_COUNT: Symbol = symbol_short!("W_COUNT");

#[contract]
pub struct WarrantyContract;

#[contractimpl]
impl WarrantyContract {

    // Function to issue a new warranty token
    pub fn issue_warranty(
        env: Env, 
        product_name: String, 
        owner: Address,
        warranty_period_days: u64
    ) -> u64 {
        
        // Increment warranty counter
        let mut warranty_count: u64 = env.storage().instance().get(&WARRANTY_COUNT).unwrap_or(0);
        warranty_count += 1;

        // Get current timestamp
        let issue_time = env.ledger().timestamp();
        
        // Calculate expiry date (convert days to seconds: days * 24 * 60 * 60)
        let expiry_time = issue_time + (warranty_period_days * 86400);

        // Create new warranty record
        let new_warranty = Warranty {
            product_id: warranty_count,
            product_name: product_name.clone(),
            owner: owner.clone(),
            issue_date: issue_time,
            expiry_date: expiry_time,
            is_active: true,
        };

        // Store the warranty
        env.storage().instance().set(
            &WarrantyBook::Warranty(warranty_count), 
            &new_warranty
        );

        // Update counter
        env.storage().instance().set(&WARRANTY_COUNT, &warranty_count);

        // Extend storage TTL
        env.storage().instance().extend_ttl(5000, 5000);

        log!(&env, "Warranty issued for Product ID: {}", warranty_count);

        warranty_count
    }

    // Function to check warranty status
    pub fn check_warranty(env: Env, product_id: u64) -> Warranty {
        let key = WarrantyBook::Warranty(product_id);
        
        let mut warranty = env.storage().instance().get(&key).unwrap_or(Warranty {
            product_id: 0,
            product_name: String::from_str(&env, "Not_Found"),
            owner: Address::from_string(&String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
            issue_date: 0,
            expiry_date: 0,
            is_active: false,
        });

        // Check if warranty has expired
        if warranty.is_active {
            let current_time = env.ledger().timestamp();
            if current_time > warranty.expiry_date {
                warranty.is_active = false;
            }
        }

        warranty
    }

    // Function to claim/redeem warranty (marks warranty as used)
    pub fn claim_warranty(env: Env, product_id: u64, claimant: Address) {
        let key = WarrantyBook::Warranty(product_id);
        
        let mut warranty: Warranty = env.storage().instance().get(&key)
            .expect("Warranty not found");

        // Verify the claimant is the owner
        if warranty.owner != claimant {
            log!(&env, "Unauthorized: Only owner can claim warranty");
            panic!("Unauthorized claim attempt");
        }

        // Check if warranty is still active
        let current_time = env.ledger().timestamp();
        if current_time > warranty.expiry_date {
            log!(&env, "Warranty has expired");
            panic!("Warranty expired");
        }

        if !warranty.is_active {
            log!(&env, "Warranty already claimed");
            panic!("Warranty already claimed");
        }

        // Mark warranty as claimed
        warranty.is_active = false;

        // Update storage
        env.storage().instance().set(&key, &warranty);
        env.storage().instance().extend_ttl(5000, 5000);

        log!(&env, "Warranty claimed for Product ID: {}", product_id);
    }

    // Function to get total warranties issued
    pub fn get_total_warranties(env: Env) -> u64 {
        env.storage().instance().get(&WARRANTY_COUNT).unwrap_or(0)
    }
}