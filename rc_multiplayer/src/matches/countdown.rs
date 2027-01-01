pub fn match_countdown(players: Vec<(super::generic::UserSender, std::sync::Arc<super::generic::UserState>)>, game_start: chrono::DateTime<chrono::Utc>) {
    tokio::spawn(do_match_countdown_async(players, game_start));
}

pub fn time_to_game_start_payload(game_start: chrono::DateTime<chrono::Utc>) -> rlnl::events::GameTime {
    let now = chrono::Utc::now();
    let time_until_start = game_start.signed_duration_since(now);
    let time_until_start_f32 = (time_until_start.abs().num_milliseconds() as f32) / 1000.0;
    rlnl::events::GameTime(time_until_start_f32)
}

async fn do_match_countdown_async(players: Vec<(super::generic::UserSender, std::sync::Arc<super::generic::UserState>)>, game_start: chrono::DateTime<chrono::Utc>) {
    let now = chrono::Utc::now();
    let time_until_start = game_start.signed_duration_since(now);
    let is_reconnect = time_until_start < chrono::TimeDelta::zero();

    if !is_reconnect {
        let payload = time_to_game_start_payload(game_start);
        let mut sent_to = std::collections::HashSet::new();
        for player in players.iter() {
            if !sent_to.insert(std::sync::Arc::as_ptr(&player.0.connection) as usize) { continue; }
            let sender = player.0.rlnl();
            if let Err(e) = sender.send_data(
                &payload,
                rlnl::event_code::NetworkEvent::TimeToGameStart,
                literustlib::packet::Property::ReliableOrdered,
                &player.0.connection)
            .await {
                log::error!("Failed to send TimeToGameStart to a user: {}", e);
            }
        }

        tokio::time::sleep(time_until_start.to_std().unwrap_or_default()).await;
    } else {
        let payload = rlnl::events::GameTime(0.01);
        let mut sent_to = std::collections::HashSet::new();
        for player in players.iter() {
            if !sent_to.insert(std::sync::Arc::as_ptr(&player.0.connection) as usize) { continue; }
            let sender = player.0.rlnl();
            if let Err(e) = sender.send_data(
                &payload,
                rlnl::event_code::NetworkEvent::TimeToGameStart,
                literustlib::packet::Property::ReliableOrdered,
                &player.0.connection)
            .await {
                log::error!("Failed to send fake TimeToGameStart to a user: {}", e);
            }
        }
    }
    log::info!("Sending starting game event to {} players (reconnect? {})", players.len(), is_reconnect);
    let payload = rlnl::events::ingame::GameStart {
        is_reconnecting: if is_reconnect { 1 } else { 0 },
    };
    let mut sent_to = std::collections::HashSet::new();
    for player in players.iter() {
        if !sent_to.insert(std::sync::Arc::as_ptr(&player.0.connection) as usize) { continue; }
        let sender = player.0.rlnl();
        if let Err(e) = sender.send_data(
            &payload,
            rlnl::event_code::NetworkEvent::GameStarted,
            literustlib::packet::Property::ReliableOrdered,
            &player.0.connection)
        .await {
            log::error!("Failed to send GameStarted event to a user: {}", e);
        }
    }

    tokio::time::sleep(std::time::Duration::ZERO).await; // is this necessary?

    for player in players {
        player.1.mode.store(super::generic::ConnectionMode::InGame.to_u8(), std::sync::atomic::Ordering::Relaxed);
    }
}
