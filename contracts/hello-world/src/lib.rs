#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, String, Address, symbol_short, Symbol};

// Structure to store luxury item details
#[contracttype]
#[derive(Clone)]
pub struct LuxuryItem {
    pub item_id: u64,
    pub brand: String,
    pub model: String,
    pub serial_number: String,
    pub owner: Address,
    pub auth_time: u64,
    pub is_authentic: bool,
}

// Mapping item_id to LuxuryItem
#[contracttype]
pub enum ItemRegistry {
    Item(u64)
}

// Counter for generating unique item IDs
const ITEM_COUNT: Symbol = symbol_short!("ITEM_CNT");

#[contract]
pub struct LuxuryAuthContract;

#[contractimpl]
impl LuxuryAuthContract {
    
    // Function to authenticate and register a new luxury item
    pub fn authenticate_item(
        env: Env, 
        owner: Address,
        brand: String, 
        model: String, 
        serial_number: String
    ) -> u64 {
        // Verify the owner is authorized
        owner.require_auth();
        
        // Get current item count and increment
        let mut item_count: u64 = env.storage().instance().get(&ITEM_COUNT).unwrap_or(0);
        item_count += 1;
        
        // Get current timestamp
        let auth_time = env.ledger().timestamp();
        
        // Create new luxury item record
        let luxury_item = LuxuryItem {
            item_id: item_count,
            brand,
            model,
            serial_number,
            owner: owner.clone(),
            auth_time,
            is_authentic: true,
        };
        
        // Store the item in registry
        env.storage().instance().set(&ItemRegistry::Item(item_count), &luxury_item);
        
        // Update item count
        env.storage().instance().set(&ITEM_COUNT, &item_count);
        
        // Extend TTL for storage
        env.storage().instance().extend_ttl(17280, 17280); // ~30 days
        
        log!(&env, "Luxury item authenticated with ID: {}", item_count);
        
        item_count
    }
    
    // Function to transfer ownership of a luxury item
    pub fn transfer_ownership(
        env: Env, 
        item_id: u64, 
        current_owner: Address,
        new_owner: Address
    ) {
        // Verify current owner is authorized
        current_owner.require_auth();
        
        // Retrieve the item
        let mut item = Self::view_item(env.clone(), item_id);
        
        // Verify the item exists and current owner matches
        if item.item_id == 0 {
            log!(&env, "Item not found!");
            panic!("Item does not exist!");
        }
        
        if item.owner != current_owner {
            log!(&env, "Unauthorized transfer attempt!");
            panic!("You are not the owner of this item!");
        }
        
        // Transfer ownership
        item.owner = new_owner.clone();
        
        // Update the item in registry
        env.storage().instance().set(&ItemRegistry::Item(item_id), &item);
        
        env.storage().instance().extend_ttl(17280, 17280);
        
        log!(&env, "Item ID: {} transferred to new owner", item_id);
    }
    
    // Function to verify authenticity and view item details
    pub fn view_item(env: Env, item_id: u64) -> LuxuryItem {
        let key = ItemRegistry::Item(item_id);
        
        env.storage().instance().get(&key).unwrap_or(LuxuryItem {
            item_id: 0,
            brand: String::from_str(&env, "Not_Found"),
            model: String::from_str(&env, "Not_Found"),
            serial_number: String::from_str(&env, "Not_Found"),
            owner: Address::from_string(&String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
            auth_time: 0,
            is_authentic: false,
        })
    }
    
    // Function to get total authenticated items count
    pub fn get_total_items(env: Env) -> u64 {
        env.storage().instance().get(&ITEM_COUNT).unwrap_or(0)
    }
}