#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, Env, String, Symbol, symbol_short};

// Project Title: Decentralized Task Manager
// Project Description: A blockchain-based task management system that allows users to create, 
// complete, and track tasks in a transparent and immutable manner on the Stellar network.

// Task structure to store task details
#[contracttype]
#[derive(Clone)]
pub struct Task {
    pub id: u64,
    pub title: String,
    pub description: String,
    pub completed: bool,
    pub created_at: u64,
}

// Key for storing total task count
const TASK_COUNT: Symbol = symbol_short!("T_COUNT");

// Mapping task ID to Task data
#[contracttype]
pub enum TaskBook {
    Task(u64)
}

#[contract]
pub struct TaskManagerContract;

#[contractimpl]
impl TaskManagerContract {
    
    /// Creates a new task with given title and description
    /// Returns the unique task ID
    pub fn create_task(env: Env, title: String, description: String) -> u64 {
        // Get current task count and increment
        let mut task_count: u64 = env.storage().instance().get(&TASK_COUNT).unwrap_or(0);
        task_count += 1;
        
        // Get current timestamp
        let timestamp = env.ledger().timestamp();
        
        // Create new task instance
        let new_task = Task {
            id: task_count,
            title,
            description,
            completed: false,
            created_at: timestamp,
        };
        
        // Store task in contract storage
        env.storage().instance().set(&TaskBook::Task(task_count), &new_task);
        
        // Update task count
        env.storage().instance().set(&TASK_COUNT, &task_count);
        
        // Extend storage TTL
        env.storage().instance().extend_ttl(5000, 5000);
        
        // Return task ID
        task_count
    }
    
    /// Marks a task as completed
    pub fn complete_task(env: Env, task_id: u64) {
        let mut task = Self::get_task(env.clone(), task_id);
        
        // Check if task exists and is not already completed
        if task.id == 0 {
            panic!("Task not found");
        }
        
        if task.completed {
            panic!("Task already completed");
        }
        
        // Mark task as completed
        task.completed = true;
        
        // Update task in storage
        env.storage().instance().set(&TaskBook::Task(task_id), &task);
        
        // Extend storage TTL
        env.storage().instance().extend_ttl(5000, 5000);
    }
    
    /// Retrieves task details by task ID
    pub fn get_task(env: Env, task_id: u64) -> Task {
        let key = TaskBook::Task(task_id);
        
        env.storage().instance().get(&key).unwrap_or(Task {
            id: 0,
            title: String::from_str(&env, "Not Found"),
            description: String::from_str(&env, "Not Found"),
            completed: false,
            created_at: 0,
        })
    }
    
    /// Returns the total number of tasks created
    pub fn get_total_tasks(env: Env) -> u64 {
        env.storage().instance().get(&TASK_COUNT).unwrap_or(0)
    }
}