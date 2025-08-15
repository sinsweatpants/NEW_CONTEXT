// src/core_services/notification_service.rs

use crate::core_services::user_management::User;

// Function to send notifications
pub fn send_notification(user: &User, message: &str) {
    // Logic to send a notification
    println!("Sending notification to {}: {}", user.username, message);
}
