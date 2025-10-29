#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Symbol, String, Address, symbol_short};

// Struct to store auction details for an NFT artwork
#[contracttype]
#[derive(Clone)]
pub struct Auction {
    pub auction_id: u64,
    pub nft_title: String,
    pub artist: Address,
    pub starting_price: u64,
    pub current_bid: u64,
    pub highest_bidder: Option<Address>,
    pub end_time: u64,
    pub is_active: bool,
}

// Enum for mapping auction ID to auction data
#[contracttype]
pub enum AuctionBook {
    Auction(u64)
}

// Counter for generating unique auction IDs
const AUCTION_COUNT: Symbol = symbol_short!("A_COUNT");

#[contract]
pub struct DigitalArtAuction;

#[contractimpl]
impl DigitalArtAuction {
    
    // Function to create a new auction for NFT artwork
    pub fn create_auction(
        env: Env, 
        nft_title: String, 
        artist: Address,
        starting_price: u64,
        duration: u64
    ) -> u64 {
        // Get and increment auction counter
        let mut auction_count: u64 = env.storage().instance().get(&AUCTION_COUNT).unwrap_or(0);
        auction_count += 1;
        
        // Calculate auction end time
        let current_time = env.ledger().timestamp();
        let end_time = current_time + duration;
        
        // Create new auction instance
        let new_auction = Auction {
            auction_id: auction_count,
            nft_title: nft_title.clone(),
            artist: artist.clone(),
            starting_price,
            current_bid: starting_price,
            highest_bidder: None,
            end_time,
            is_active: true,
        };
        
        // Store auction data
        env.storage().instance().set(&AuctionBook::Auction(auction_count), &new_auction);
        env.storage().instance().set(&AUCTION_COUNT, &auction_count);
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Auction created with ID: {}", auction_count);
        auction_count
    }
    
    // Function to place a bid on an active auction
    pub fn place_bid(env: Env, auction_id: u64, bidder: Address, bid_amount: u64) {
        let mut auction = Self::view_auction(env.clone(), auction_id);
        
        // Validate auction exists and is active
        if auction.auction_id == 0 {
            log!(&env, "Auction not found!");
            panic!("Auction not found!");
        }
        
        let current_time = env.ledger().timestamp();
        
        // Check if auction is still active
        if !auction.is_active || current_time > auction.end_time {
            log!(&env, "Auction has ended!");
            panic!("Auction has ended!");
        }
        
        // Validate bid amount is higher than current bid
        if bid_amount <= auction.current_bid {
            log!(&env, "Bid must be higher than current bid!");
            panic!("Bid must be higher than current bid!");
        }
        
        // Update auction with new bid
        auction.current_bid = bid_amount;
        auction.highest_bidder = Some(bidder.clone());
        
        // Store updated auction
        env.storage().instance().set(&AuctionBook::Auction(auction_id), &auction);
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "New bid placed: {} by bidder", bid_amount);
    }
    
    // Function to end an auction and declare winner
    pub fn end_auction(env: Env, auction_id: u64) {
        let mut auction = Self::view_auction(env.clone(), auction_id);
        
        // Validate auction exists
        if auction.auction_id == 0 {
            log!(&env, "Auction not found!");
            panic!("Auction not found!");
        }
        
        let current_time = env.ledger().timestamp();
        
        // Check if auction time has passed
        if current_time < auction.end_time {
            log!(&env, "Auction has not ended yet!");
            panic!("Auction has not ended yet!");
        }
        
        // Check if auction is still active
        if !auction.is_active {
            log!(&env, "Auction already ended!");
            panic!("Auction already ended!");
        }
        
        // Mark auction as inactive
        auction.is_active = false;
        
        // Store updated auction
        env.storage().instance().set(&AuctionBook::Auction(auction_id), &auction);
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Auction {} ended. Winner gets the NFT!", auction_id);
    }
    
    // Function to view auction details
    pub fn view_auction(env: Env, auction_id: u64) -> Auction {
        let key = AuctionBook::Auction(auction_id);
        
        env.storage().instance().get(&key).unwrap_or(Auction {
            auction_id: 0,
            nft_title: String::from_str(&env, "Not_Found"),
            artist: Address::from_string(&String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
            starting_price: 0,
            current_bid: 0,
            highest_bidder: None,
            end_time: 0,
            is_active: false,
        })
    }
}
