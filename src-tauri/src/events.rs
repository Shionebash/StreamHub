use std::time::{Duration, Instant};

use tauri::{AppHandle, Emitter};

use crate::downloader::DownloadStatus;
use crate::state::{AppState, ChatEventDto, UpdateStateDto};
use crate::{emote_cache, mining, sevent, updater};

/// Spawns all background event-bridge threads once during app setup.
pub fn spawn_bridges(app: AppHandle, state: AppState) {
    let (chat_rx, mining_rx, sevent_rx, download_rx) = {
        let mut ch = state.channels.lock().unwrap_or_else(|e| e.into_inner());
        (
            ch.chat_rx.take(),
            ch.mining_rx.take(),
            ch.sevent_rx.take(),
            ch.download_rx.take(),
        )
    };

    if let Some(rx) = chat_rx {
        let app = app.clone();
        let state = state.clone();
        std::thread::Builder::new()
            .name("bridge-chat".into())
            .spawn(move || {
                while let Ok(ev) = rx.recv() {
                    if let Some(connected) = ev.connected {
                        state.lock().chat_connected = connected;
                        let _ = app.emit(
                            "chat://status",
                            serde_json::json!({
                                "connected": connected,
                                "channel": if ev.channel.is_empty() { None } else { Some(ev.channel.clone()) },
                            }),
                        );
                    }
                    if !ev.emote_sets.is_empty() {
                        let should_fetch = {
                            let mut g = state.lock();
                            let changed = g.chat_emote_sets != ev.emote_sets;
                            if changed || !g.my_emotes_fetched {
                                g.chat_emote_sets = ev.emote_sets.clone();
                                true
                            } else {
                                false
                            }
                        };
                        if should_fetch {
                            state.fetch_my_emotes(app.clone(), ev.emote_sets.clone());
                        }
                    }
                    let dto = ChatEventDto::from(&ev);
                    let _ = app.emit("chat://event", dto);
                }
            })
            .ok();
    }

    if let Some(rx) = mining_rx {
        let app = app.clone();
        let state = state.clone();
        std::thread::Builder::new()
            .name("bridge-mining".into())
            .spawn(move || {
                while let Ok(ev) = rx.recv() {
                    match ev {
                        mining::Event::Connected(ok) => {
                            let mut g = state.lock();
                            g.mining_connected = ok;
                            g.mining_log.push(if ok {
                                "PubSub conectado".to_string()
                            } else {
                                "PubSub desconectado".to_string()
                            });
                        }
                        mining::Event::PubSubUnavailable => {
                            let mut g = state.lock();
                            g.mining_pubsub_unavailable = true;
                            g.mining_log
                                .push("PubSub no disponible (usando sondeo GQL)".to_string());
                        }
                        mining::Event::PubSubAuthRejected(err) => {
                            let mut g = state.lock();
                            g.mining_auth_error = Some(err.clone());
                            g.mining_log.push(format!("Error auth PubSub: {err}"));
                        }
                        mining::Event::Points {
                            channel,
                            balance,
                            earned,
                        } => {
                            let mut g = state.lock();
                            g.mining_points.insert(channel.clone(), balance);
                            if earned > 0 {
                                g.mining_log.push(format!(
                                    "+{earned} pts en #{channel} (total: {balance})"
                                ));
                            }
                        }
                        mining::Event::ChannelContext { channel, context } => {
                            let mut g = state.lock();
                            if let Some(bal) = context.balance {
                                g.mining_points.insert(channel.clone(), bal);
                            }
                            g.mining_contexts.insert(channel, context);
                        }
                        mining::Event::WatchTick { channel, ticks } => {
                            let mut g = state.lock();
                            g.mining_watch_ticks.insert(channel, ticks);
                        }
                        mining::Event::Chest(chest) => {
                            let mut g = state.lock();
                            if !g
                                .mining_chests
                                .iter()
                                .any(|c| c.claim_id == chest.claim_id)
                            {
                                g.mining_log.push(format!(
                                    "Cofre disponible en #{} (+{})",
                                    chest.channel, chest.points
                                ));
                                g.mining_chests.push(chest);
                            }
                        }
                        mining::Event::Claimed { channel, balance } => {
                            let mut g = state.lock();
                            g.mining_chests.retain(|c| c.channel != channel);
                            if balance >= 0 {
                                g.mining_points.insert(channel.clone(), balance as u64);
                            }
                            g.mining_log
                                .push(format!("Cofre reclamado en #{channel}"));
                            drop(g);
                            AppState::emit_toast(
                                &app,
                                format!("Cofre reclamado en #{channel}"),
                                "success",
                            );
                        }
                        mining::Event::ClaimFailed(err) => {
                            state.push_mining_log(format!("Error al reclamar cofre: {err}"));
                            AppState::emit_toast(
                                &app,
                                format!("Error al reclamar cofre: {err}"),
                                "error",
                            );
                        }
                        mining::Event::Redeemed {
                            channel,
                            reward_title,
                            cost,
                        } => {
                            state.push_mining_log(format!(
                                "Canjeado '{reward_title}' en #{channel} (-{cost} pts)"
                            ));
                            AppState::emit_toast(
                                &app,
                                format!("Canjeado '{reward_title}' en #{channel}"),
                                "success",
                            );
                        }
                        mining::Event::RedeemFailed {
                            channel,
                            reward_title,
                            error,
                        } => {
                            state.push_mining_log(format!(
                                "Error al canjear '{reward_title}' en #{channel}: {error}"
                            ));
                            AppState::emit_toast(
                                &app,
                                format!("No se pudo canjear '{reward_title}': {error}"),
                                "error",
                            );
                        }
                        mining::Event::DropProgress {
                            drop_id,
                            channel,
                            current,
                            required,
                        } => {
                            let mut g = state.lock();
                            g.mining_drops.insert(drop_id, (current, required));
                            if current >= required {
                                g.mining_log
                                    .push(format!("Drop completado en #{channel}"));
                            }
                        }
                        mining::Event::DropClaim { instance, channel } => {
                            state.push_mining_log(format!(
                                "Drop listo para reclamar en #{channel} ({instance})"
                            ));
                        }
                        mining::Event::DropClaimed { instance, channel } => {
                            state.push_mining_log(format!(
                                "Drop reclamado en #{channel} ({instance})"
                            ));
                            AppState::emit_toast(
                                &app,
                                format!("Drop reclamado en #{channel}"),
                                "success",
                            );
                        }
                        mining::Event::DropClaimFailed { channel, error } => {
                            state.push_mining_log(format!(
                                "Error al reclamar drop en #{channel}: {error}"
                            ));
                        }
                    }
                    state.emit_mining(&app);
                }
            })
            .ok();
    }

    if let Some(rx) = sevent_rx {
        let app = app.clone();
        let state = state.clone();
        std::thread::Builder::new()
            .name("bridge-7tv".into())
            .spawn(move || {
                while let Ok(ev) = rx.recv() {
                    match ev {
                        sevent::Event::Connected(_) => {}
                        sevent::Event::EmotesUpdated { channel, emotes } => {
                            let login = {
                                let mut g = state.lock();
                                let login = g
                                    .sevent_id_to_login
                                    .get(&channel)
                                    .cloned()
                                    .unwrap_or_else(|| channel.clone());
                                let list = g.seven_channel.entry(login.clone()).or_default();
                                for emote in emotes {
                                    if !list.iter().any(|e| e.id == emote.id) {
                                        list.push(emote);
                                    }
                                }
                                emote_cache::write_list(&login, "7tv", list);
                                g.emote_generation = g.emote_generation.wrapping_add(1);
                                login
                            };
                            AppState::emit_emotes_updated(&app, &login);
                        }
                        sevent::Event::Cosmetic { channel, name } => {
                            let login = state
                                .lock()
                                .sevent_id_to_login
                                .get(&channel)
                                .cloned()
                                .unwrap_or(channel);
                            AppState::emit_toast(
                                &app,
                                format!("7TV: {name} en #{login}"),
                                "info",
                            );
                        }
                    }
                }
            })
            .ok();
    }

    if let Some(rx) = download_rx {
        let app = app.clone();
        let state = state.clone();
        std::thread::Builder::new()
            .name("bridge-downloads".into())
            .spawn(move || {
                while let Ok(ev) = rx.recv() {
                    let mut toast: Option<(String, &str)> = None;
                    {
                        let mut g = state.lock();
                        if let Some(job) = g.downloads.iter_mut().find(|j| j.id == ev.id) {
                            match &ev.status {
                                DownloadStatus::Done { path, .. } => {
                                    let name = path
                                        .file_name()
                                        .and_then(|n| n.to_str())
                                        .unwrap_or(&job.title);
                                    toast = Some((format!("Descarga lista: {name}"), "success"));
                                }
                                DownloadStatus::Failed { error } => {
                                    toast = Some((
                                        format!("Descarga fallida ({}): {error}", job.title),
                                        "error",
                                    ));
                                }
                                DownloadStatus::Cancelled => {
                                    toast = Some((
                                        format!("Descarga cancelada: {}", job.title),
                                        "info",
                                    ));
                                }
                                _ => {}
                            }
                            let remove_cancel = !ev.status.is_active();
                            job.status = ev.status;
                            if remove_cancel {
                                g.download_cancels.remove(&ev.id);
                            }
                        }
                    }
                    state.emit_downloads(&app);
                    if let Some((msg, level)) = toast {
                        AppState::emit_toast(&app, msg, level);
                    }
                }
            })
            .ok();
    }

    // Monitor thread: 1s tick checking finished external players, 60s live refresh, 2h updater check.
    let app_mon = app.clone();
    let state_mon = state.clone();
    std::thread::Builder::new()
        .name("monitor".into())
        .spawn(move || {
            let mut last_live = Instant::now();
            let mut last_update = Instant::now();
            loop {
                std::thread::sleep(Duration::from_secs(1));

                let mut running_changed = false;
                {
                    let mut g = state_mon.lock();
                    let before = g.running.len();
                    g.running.retain(|_, s| match s.child.try_wait() {
                        Ok(Some(_)) | Err(_) => false,
                        Ok(None) => true,
                    });
                    if g.running.len() != before {
                        running_changed = true;
                    }
                    let before_media = g.media_running.len();
                    g.media_running.retain_mut(|(_, s)| match s.child.try_wait() {
                        Ok(Some(_)) | Err(_) => false,
                        Ok(None) => true,
                    });
                    if g.media_running.len() != before_media {
                        running_changed = true;
                    }
                }
                if running_changed {
                    state_mon.emit_running(&app_mon);
                }

                // 60s automatic live refresh
                if last_live.elapsed() >= Duration::from_secs(60) {
                    last_live = Instant::now();
                    state_mon.spawn_live_refresh(app_mon.clone());
                }

                // 2h automatic update check
                if last_update.elapsed() >= Duration::from_secs(2 * 3600) {
                    last_update = Instant::now();
                    let auto_update = state_mon.lock().cfg.auto_update;
                    if auto_update {
                        let app_u = app_mon.clone();
                        let state_u = state_mon.clone();
                        std::thread::Builder::new()
                            .name("auto-update".into())
                            .spawn(move || {
                                if let Ok(updater::UpdateCheck::Available(release)) =
                                    updater::check_latest()
                                {
                                    let mut g = state_u.lock();
                                    g.available_release = Some(release.clone());
                                    g.update_state = UpdateStateDto::Available { release };
                                    drop(g);
                                    state_u.emit_updater(&app_u);
                                }
                            })
                            .ok();
                    }
                }
            }
        })
        .ok();
}
