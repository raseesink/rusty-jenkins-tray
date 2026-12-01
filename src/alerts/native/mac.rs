use crate::alerts::{AlertBackend, AlertError, AlertMessage, Permission};
use mac_usernotifications::{AuthorizationStatus, Notification, NotificationSettings};
use std::{future::Future, time::Duration};
#[derive(Default)]
pub struct NativeAlerts {
    _private: (),
}
impl AlertBackend for NativeAlerts {
    fn permission(&mut self, request: bool) -> Result<Permission, AlertError> {
        if request {
            wait(
                mac_usernotifications::request_auth(),
                Duration::from_secs(5),
            )
            .map(authorized)
        } else {
            wait(
                mac_usernotifications::get_notification_settings(),
                Duration::from_secs(5),
            )
            .map(settings_permission)
        }
    }
    fn send(&mut self, message: &AlertMessage) -> Result<(), AlertError> {
        wait(
            schedule_delivery(notification(message)),
            Duration::from_secs(5),
        )
        .map(drop)
    }
}

fn notification(message: &AlertMessage) -> Notification {
    let mut notification = Notification::new()
        .title(&message.title)
        .message(&message.body);
    if message.sound {
        notification = notification.sound(mac_usernotifications::sound::DEFAULT);
    }
    notification
}

fn schedule_delivery(
    notification: Notification,
) -> impl Future<Output = Result<String, mac_usernotifications::Error>> {
    // This API queues delivery without registering an unused response sender.
    mac_usernotifications::send(notification)
}

fn authorized(granted: bool) -> Permission {
    if granted {
        Permission::Granted
    } else {
        Permission::Denied
    }
}
fn settings_permission(settings: NotificationSettings) -> Permission {
    match settings.authorization_status {
        AuthorizationStatus::Authorized
        | AuthorizationStatus::Provisional
        | AuthorizationStatus::Ephemeral => Permission::Granted,
        AuthorizationStatus::Denied => Permission::Denied,
        AuthorizationStatus::NotDetermined => Permission::NotDetermined,
        AuthorizationStatus::Unknown => Permission::Unknown,
    }
}
fn wait<T, E>(
    future: impl Future<Output = Result<T, E>>,
    timeout: Duration,
) -> Result<T, AlertError> {
    futures_lite::future::block_on(futures_lite::future::or(
        async { future.await.map_err(native_error) },
        async {
            futures_timer::Delay::new(timeout).await;
            Err(AlertError::Timeout)
        },
    ))
}
fn native_error<E>(_: E) -> AlertError {
    AlertError::Native
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn delivery_uses_a_scheduling_receipt_and_rejects_an_unbundled_process() {
        for sound in [false, true] {
            let message = AlertMessage::test(sound);
            let receipt: Result<String, _> =
                futures_lite::future::block_on(schedule_delivery(notification(&message)));
            assert_eq!(
                receipt,
                Err(mac_usernotifications::Error::NoBundleIdentifier)
            );
        }
    }

    #[test]
    fn maps_os_authorization_and_bounds_native_waits() {
        use mac_usernotifications::NotificationSettingStatus as S;
        for (status, permission) in [
            (AuthorizationStatus::Authorized, Permission::Granted),
            (AuthorizationStatus::Provisional, Permission::Granted),
            (AuthorizationStatus::Ephemeral, Permission::Granted),
            (AuthorizationStatus::Denied, Permission::Denied),
            (
                AuthorizationStatus::NotDetermined,
                Permission::NotDetermined,
            ),
            (AuthorizationStatus::Unknown, Permission::Unknown),
        ] {
            let settings = NotificationSettings {
                authorization_status: status,
                alert_enabled: S::Enabled,
                badge_enabled: S::Enabled,
                sound_enabled: S::Enabled,
                lock_screen_enabled: S::Enabled,
                notification_center_enabled: S::Enabled,
            };
            assert_eq!(settings_permission(settings), permission);
        }
        assert_eq!(authorized(true), Permission::Granted);
        assert_eq!(authorized(false), Permission::Denied);
        assert_eq!(
            wait(std::future::ready(Ok::<_, ()>(7)), Duration::from_secs(1)),
            Ok(7)
        );
        assert_eq!(
            wait(
                std::future::ready(Err::<(), _>("secret OS data")),
                Duration::from_secs(1)
            ),
            Err(AlertError::Native)
        );
    }

    #[test]
    fn delivery_timeout_drops_the_pending_future() {
        use std::cell::Cell;

        struct OnDrop<'a>(&'a Cell<bool>);
        impl Drop for OnDrop<'_> {
            fn drop(&mut self) {
                self.0.set(true);
            }
        }

        let dropped = Cell::new(false);
        let guard = OnDrop(&dropped);
        let pending = std::future::poll_fn(move |_| {
            let _ = &guard;
            std::task::Poll::<Result<String, ()>>::Pending
        });
        assert_eq!(
            wait(pending, Duration::from_millis(1)),
            Err(AlertError::Timeout)
        );
        assert!(dropped.get());
    }
}

#[cfg(test)]
#[path = "../../../tests/support/macos_alert_probe.rs"]
mod delivery_probe;
