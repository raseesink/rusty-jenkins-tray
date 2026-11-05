use crate::alerts::{AlertBackend, AlertError, AlertMessage, Permission, toast_xml};
use windows::{
    Data::Xml::Dom::XmlDocument,
    UI::Notifications::{NotificationSetting, ToastNotification, ToastNotificationManager},
    core::HSTRING,
};
use winreg::{RegKey, enums::HKEY_CURRENT_USER};
pub struct NativeAlerts {
    application_id: String,
}
impl Default for NativeAlerts {
    fn default() -> Self {
        Self {
            application_id: crate::bundle::APP_ID.into(),
        }
    }
}
impl AlertBackend for NativeAlerts {
    fn permission(&mut self, request: bool) -> Result<Permission, AlertError> {
        let registry = RegKey::predef(HKEY_CURRENT_USER);
        let path = format!("Software\\Classes\\AppUserModelId\\{}", self.application_id);
        if request {
            let (key, _) = registry.create_subkey(&path).map_err(native_error)?;
            key.set_value("DisplayName", &"Rusty Jenkins Tray")
                .map_err(native_error)?;
            key.set_value("ShowInSettings", &1_u32)
                .map_err(native_error)?;
        } else {
            match registry.open_subkey(&path) {
                Ok(_) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                    return Ok(Permission::NotDetermined);
                }
                Err(error) => return Err(native_error(error)),
            }
        }
        ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(&self.application_id))
            .and_then(|notifier| notifier.Setting())
            .map(setting_permission)
            .map_err(native_error)
    }
    fn send(&mut self, message: &AlertMessage) -> Result<(), AlertError> {
        let xml = XmlDocument::new().map_err(native_error)?;
        xml.LoadXml(&HSTRING::from(toast_xml(message)))
            .map_err(native_error)?;
        let toast = ToastNotification::CreateToastNotification(&xml).map_err(native_error)?;
        ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(&self.application_id))
            .and_then(|notifier| notifier.Show(&toast))
            .map_err(native_error)
    }
}
fn setting_permission(setting: NotificationSetting) -> Permission {
    if setting == NotificationSetting::Enabled {
        Permission::Granted
    } else {
        Permission::Denied
    }
}
fn native_error<E>(_: E) -> AlertError {
    AlertError::Native
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn permission_mapping_and_own_disposable_registration() {
        for setting in [
            NotificationSetting::Enabled,
            NotificationSetting::DisabledForApplication,
            NotificationSetting::DisabledForUser,
            NotificationSetting::DisabledByGroupPolicy,
            NotificationSetting::DisabledByManifest,
        ] {
            assert_eq!(
                setting_permission(setting),
                if setting == NotificationSetting::Enabled {
                    Permission::Granted
                } else {
                    Permission::Denied
                }
            );
        }
        let _ = NativeAlerts::default();
        let id = format!("org.rustyjenkinstray.tests.{}", std::process::id());
        let path = format!("Software\\Classes\\AppUserModelId\\{id}");
        let mut backend = NativeAlerts { application_id: id };
        assert_eq!(backend.permission(false), Ok(Permission::NotDetermined));
        let _ = backend.permission(true);
        let _ = backend.permission(false);
        // Native fixture only: no real user/controller content and no sound.
        let _ = backend.send(&AlertMessage::test(false));
        RegKey::predef(HKEY_CURRENT_USER)
            .delete_subkey_all(&path)
            .unwrap();
        assert_eq!(
            native_error(std::io::Error::other("secret")),
            AlertError::Native
        );
        assert_eq!(
            native_error(windows::core::Error::from_hresult(windows::core::HRESULT(
                -1
            ))),
            AlertError::Native
        );
    }
}
