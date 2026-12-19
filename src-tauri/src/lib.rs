mod ci_smoke;
mod commands;
mod db;
mod domain;
mod external_media;
mod facebook;
mod local_ai_native;
mod mastodon;
mod media_staging;
mod media_tools;
mod secrets;
mod software_update;
mod tiktok;
mod twitter;

use tauri::Manager;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            secrets::initialize_namespace(&app.config().identifier)?;

            #[cfg(desktop)]
            app.handle()
                .plugin(tauri_plugin_updater::Builder::new().build())?;

            let database = db::Database::initialize(app.handle())?;
            #[cfg(all(
                feature = "siri-preview",
                debug_assertions,
                target_os = "macos",
                target_arch = "aarch64"
            ))]
            let _ = db::siri_count::OWNER.set(database.clone());
            app.manage(database);
            app.manage(local_ai_native::NativeAiState::default());
            ci_smoke::maybe_spawn(app);

            Ok(())
        })
        .on_window_event(|window, event| {
            if matches!(event, tauri::WindowEvent::Destroyed) && window.label() == "main" {
                window.state::<local_ai_native::NativeAiState>().stop();
            }
        })
        .invoke_handler(tauri::generate_handler![
            local_ai_native::local_ai_native_start,
            local_ai_native::local_ai_native_tile,
            local_ai_native::local_ai_native_close,
            commands::system_health,
            commands::dashboard_summary,
            commands::app_data_directory,
            commands::clear_resolved_system_state,
            commands::run_desktop_maintenance,
            commands::recover_stale_processing_jobs,
            commands::retry_failed_account_import_jobs,
            commands::local_data_snapshot,
            commands::system_logs,
            commands::export_system_log,
            commands::clear_system_logs,
            commands::create_local_backup,
            commands::restore_local_backup,
            commands::query_posts,
            commands::account_report,
            commands::save_metric,
            commands::save_audience,
            commands::save_facebook_insight,
            commands::delete_account,
            commands::refresh_mastodon_account,
            commands::refresh_twitter_account,
            commands::refresh_facebook_page_account,
            commands::refresh_instagram_account,
            commands::import_mastodon_account_data,
            commands::import_twitter_account_data,
            commands::import_facebook_page_data,
            commands::import_instagram_account_data,
            commands::connect_tiktok_account,
            commands::import_tiktok_account_data,
            commands::import_tiktok_analytics,
            commands::queue_account_import,
            commands::queue_all_account_imports,
            commands::query_media_library,
            commands::import_media_file,
            commands::download_external_media,
            commands::local_ai_preflight_media,
            commands::create_local_ai_upscale_derivative,
            commands::save_local_ai_model_upscale_derivative,
            commands::create_local_ai_crop_derivative,
            commands::local_ai_media_search,
            commands::draft_local_ai_alt_text,
            commands::delete_media,
            commands::cleanup_orphaned_media_files,
            commands::search_external_media,
            commands::create_draft_post,
            commands::post_detail,
            commands::validate_post,
            commands::update_post,
            commands::duplicate_post,
            commands::delete_post,
            commands::bulk_delete_posts,
            commands::schedule_post,
            commands::retry_failed_post,
            commands::settings,
            commands::save_settings,
            commands::services,
            commands::service_credential_statuses,
            commands::save_service_credential,
            commands::enroll_media_staging,
            commands::start_twitter_oauth,
            commands::connect_twitter_account,
            commands::start_facebook_oauth,
            commands::exchange_facebook_oauth,
            commands::connect_facebook_pages,
            commands::connect_instagram_accounts,
            commands::register_mastodon_app,
            commands::connect_mastodon_account,
            commands::save_service,
            software_update::install_software_update_and_restart,
            commands::tags,
            commands::create_tag,
            commands::update_tag,
            commands::delete_tag,
            commands::run_due_jobs,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Dust Wave Social");
}
