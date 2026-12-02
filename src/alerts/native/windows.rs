use crate::alerts::{
    ActivationHandle, ActivationTicket, AlertBackend, AlertError, AlertMessage, Permission,
    toast_xml,
};
use std::collections::VecDeque;
use windows::{
    Data::Xml::Dom::XmlDocument,
    Foundation::TypedEventHandler,
    UI::Notifications::{
        NotificationSetting, ToastNotification, ToastNotificationHistory, ToastNotificationManager,
        ToastNotifier,
    },
    Win32::Foundation::ERROR_NOT_FOUND,
    core::{HRESULT, HSTRING, IInspectable},
};
use winreg::{RegKey, enums::HKEY_CURRENT_USER};

const SETTING_NOT_FOUND: HRESULT = HRESULT::from_win32(ERROR_NOT_FOUND.0);

pub struct NativeAlerts {
    application_id: String,
    activation: Option<ActivationHandle>,
    registrations: VecDeque<Box<dyn Registration>>,
}
impl Default for NativeAlerts {
    fn default() -> Self {
        Self {
            application_id: crate::bundle::APP_ID.into(),
            activation: None,
            registrations: VecDeque::new(),
        }
    }
}
impl AlertBackend for NativeAlerts {
    fn bind_activation(&mut self, handle: ActivationHandle) {
        self.activation = Some(handle);
    }
    fn shutdown(&mut self) -> Result<(), AlertError> {
        let mut result = Ok(());
        while let Some(mut registration) = self.registrations.pop_front() {
            if let Err(error) = registration.retire() {
                result = Err(error);
            }
        }
        result
    }
    fn permission(&mut self, request: bool) -> Result<Permission, AlertError> {
        self.permission_with(request, &mut NativeOperations)
    }
    fn send(&mut self, message: &AlertMessage) -> Result<(), AlertError> {
        self.send_with(message, &mut NativeOperations)
    }
}
trait Registration: Send {
    fn retire(&mut self) -> Result<(), AlertError>;
}
trait ToastEvents: Send {
    fn add(
        &self,
        callback: &TypedEventHandler<ToastNotification, IInspectable>,
    ) -> windows::core::Result<i64>;
    fn remove(&self, token: i64) -> windows::core::Result<()>;
}
impl ToastEvents for ToastNotification {
    fn add(
        &self,
        callback: &TypedEventHandler<ToastNotification, IInspectable>,
    ) -> windows::core::Result<i64> {
        self.Activated(callback)
    }
    fn remove(&self, token: i64) -> windows::core::Result<()> {
        self.RemoveActivated(token)
    }
}
struct NativeRegistration<T: ToastEvents> {
    toast: T,
    token: Option<i64>,
    ticket: ActivationTicket,
}
impl<T: ToastEvents> NativeRegistration<T> {
    fn new(toast: T, ticket: ActivationTicket) -> windows::core::Result<Self> {
        let callback = activation_callback(ticket.clone());
        match toast.add(&callback) {
            Ok(token) => Ok(Self {
                toast,
                token: Some(token),
                ticket,
            }),
            Err(error) => {
                ticket.retire();
                Err(error)
            }
        }
    }
}
impl<T: ToastEvents> Registration for NativeRegistration<T> {
    fn retire(&mut self) -> Result<(), AlertError> {
        self.ticket.retire();
        if let Some(token) = self.token.take() {
            self.toast.remove(token).map_err(native_error)?;
        }
        Ok(())
    }
}
impl<T: ToastEvents> Drop for NativeRegistration<T> {
    fn drop(&mut self) {
        let _ = self.retire();
    }
}
fn activation_callback(
    ticket: ActivationTicket,
) -> TypedEventHandler<ToastNotification, IInspectable> {
    TypedEventHandler::new(move |_, _| {
        ticket.request();
        Ok(())
    })
}
trait AlertOperations {
    type Key;
    type Xml;
    type Toast;
    type Notifier;
    type History;
    fn register_activation(
        &mut self,
        toast: &Self::Toast,
        ticket: ActivationTicket,
    ) -> windows::core::Result<Box<dyn Registration>>;
    fn open(&mut self, path: &str) -> std::io::Result<Self::Key>;
    fn create(&mut self, path: &str) -> std::io::Result<Self::Key>;
    fn display_name(&mut self, key: &Self::Key) -> std::io::Result<()>;
    fn show_in_settings(&mut self, key: &Self::Key) -> std::io::Result<()>;
    fn notifier(&mut self, id: &str) -> windows::core::Result<Self::Notifier>;
    fn setting(&mut self, notifier: &Self::Notifier) -> windows::core::Result<NotificationSetting>;
    fn initialize_setting(
        &mut self,
        id: &str,
        notifier: &Self::Notifier,
    ) -> windows::core::Result<()> {
        let tag = "permission";
        let group = "rjt-setup";
        let content = toast_xml(&AlertMessage {
            title: "Rusty Jenkins Tray".into(),
            body: "Notification permission setup".into(),
            sound: false,
        });
        let xml = self.document()?;
        self.load(&xml, &content)?;
        let toast = self.toast(&xml)?;
        self.set_tag(&toast, tag)?;
        self.set_group(&toast, group)?;
        self.suppress_popup(&toast, true)?;
        let history = self.history()?;
        let submitted = self.show(notifier, &toast);
        let removed = self.remove_grouped_tag(&history, tag, group, id);
        submitted.and(removed)
    }
    fn document(&mut self) -> windows::core::Result<Self::Xml>;
    fn load(&mut self, xml: &Self::Xml, content: &str) -> windows::core::Result<()>;
    fn toast(&mut self, xml: &Self::Xml) -> windows::core::Result<Self::Toast>;
    fn set_tag(&mut self, toast: &Self::Toast, tag: &str) -> windows::core::Result<()>;
    fn set_group(&mut self, toast: &Self::Toast, group: &str) -> windows::core::Result<()>;
    fn suppress_popup(&mut self, toast: &Self::Toast, suppress: bool) -> windows::core::Result<()>;
    fn history(&mut self) -> windows::core::Result<Self::History>;
    fn remove_grouped_tag(
        &mut self,
        history: &Self::History,
        tag: &str,
        group: &str,
        id: &str,
    ) -> windows::core::Result<()>;
    fn show(&mut self, notifier: &Self::Notifier, toast: &Self::Toast)
    -> windows::core::Result<()>;
}
struct NativeOperations;
impl AlertOperations for NativeOperations {
    type Key = RegKey;
    type Xml = XmlDocument;
    type Toast = ToastNotification;
    type Notifier = ToastNotifier;
    type History = ToastNotificationHistory;
    fn register_activation(
        &mut self,
        toast: &ToastNotification,
        ticket: ActivationTicket,
    ) -> windows::core::Result<Box<dyn Registration>> {
        NativeRegistration::new(toast.clone(), ticket)
            .map(|registration| Box::new(registration) as Box<dyn Registration>)
    }
    fn open(&mut self, path: &str) -> std::io::Result<RegKey> {
        RegKey::predef(HKEY_CURRENT_USER).open_subkey(path)
    }
    fn create(&mut self, path: &str) -> std::io::Result<RegKey> {
        RegKey::predef(HKEY_CURRENT_USER)
            .create_subkey(path)
            .map(|(key, _)| key)
    }
    fn display_name(&mut self, key: &RegKey) -> std::io::Result<()> {
        key.set_value("DisplayName", &"Rusty Jenkins Tray")
    }
    fn show_in_settings(&mut self, key: &RegKey) -> std::io::Result<()> {
        key.set_value("ShowInSettings", &1_u32)
    }
    fn notifier(&mut self, id: &str) -> windows::core::Result<ToastNotifier> {
        ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(id))
    }
    fn setting(&mut self, notifier: &ToastNotifier) -> windows::core::Result<NotificationSetting> {
        notifier.Setting()
    }
    fn document(&mut self) -> windows::core::Result<XmlDocument> {
        XmlDocument::new()
    }
    fn load(&mut self, xml: &XmlDocument, content: &str) -> windows::core::Result<()> {
        xml.LoadXml(&HSTRING::from(content))
    }
    fn toast(&mut self, xml: &XmlDocument) -> windows::core::Result<ToastNotification> {
        ToastNotification::CreateToastNotification(xml)
    }
    fn set_tag(&mut self, toast: &ToastNotification, tag: &str) -> windows::core::Result<()> {
        toast.SetTag(&HSTRING::from(tag))
    }
    fn set_group(&mut self, toast: &ToastNotification, group: &str) -> windows::core::Result<()> {
        toast.SetGroup(&HSTRING::from(group))
    }
    fn suppress_popup(
        &mut self,
        toast: &ToastNotification,
        suppress: bool,
    ) -> windows::core::Result<()> {
        toast.SetSuppressPopup(suppress)
    }
    fn history(&mut self) -> windows::core::Result<ToastNotificationHistory> {
        ToastNotificationManager::History()
    }
    fn remove_grouped_tag(
        &mut self,
        history: &ToastNotificationHistory,
        tag: &str,
        group: &str,
        id: &str,
    ) -> windows::core::Result<()> {
        history.RemoveGroupedTagWithId(
            &HSTRING::from(tag),
            &HSTRING::from(group),
            &HSTRING::from(id),
        )
    }
    fn show(
        &mut self,
        notifier: &ToastNotifier,
        toast: &ToastNotification,
    ) -> windows::core::Result<()> {
        notifier.Show(toast)
    }
}
impl NativeAlerts {
    fn permission_with(
        &self,
        request: bool,
        ops: &mut impl AlertOperations,
    ) -> Result<Permission, AlertError> {
        let path = format!("Software\\Classes\\AppUserModelId\\{}", self.application_id);
        if request {
            let key = ops.create(&path).map_err(native_error)?;
            ops.display_name(&key).map_err(native_error)?;
            ops.show_in_settings(&key).map_err(native_error)?;
        } else {
            match ops.open(&path) {
                Ok(_) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                    return Ok(Permission::NotDetermined);
                }
                Err(error) => return Err(native_error(error)),
            }
        }
        let notifier = ops.notifier(&self.application_id).map_err(native_error)?;
        match ops.setting(&notifier) {
            Ok(setting) => Ok(setting_permission(setting)),
            // Windows can lack a per-app setting until the first submission.
            Err(error) if error.code() == SETTING_NOT_FOUND => {
                if !request {
                    return Ok(Permission::NotDetermined);
                }
                ops.initialize_setting(&self.application_id, &notifier)
                    .and_then(|()| ops.setting(&notifier))
                    .map(setting_permission)
                    .map_err(native_error)
            }
            Err(error) => Err(native_error(error)),
        }
    }
    fn send_with(
        &mut self,
        message: &AlertMessage,
        ops: &mut impl AlertOperations,
    ) -> Result<(), AlertError> {
        if self.registrations.len() == crate::alerts::QUEUE_CAPACITY {
            self.registrations
                .pop_front()
                .expect("full registration window")
                .retire()?;
        }
        let xml = ops.document().map_err(native_error)?;
        ops.load(&xml, &toast_xml(message)).map_err(native_error)?;
        let toast = ops.toast(&xml).map_err(native_error)?;
        let registration = self
            .activation
            .as_ref()
            .map(|handle| ops.register_activation(&toast, handle.ticket()))
            .transpose()
            .map_err(native_error)?;
        ops.notifier(&self.application_id)
            .and_then(|notifier| ops.show(&notifier, &toast))
            .map_err(native_error)?;
        if let Some(registration) = registration {
            self.registrations.push_back(registration);
        }
        Ok(())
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
#[path = "../../../tests/support/alerts_windows_interactive.rs"]
mod interactive_tests;
#[cfg(test)]
#[path = "../../../tests/support/alerts_windows_operations.rs"]
mod operation_tests;
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn permission_mapping_and_unregistered_identity() {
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
        let mut backend = NativeAlerts {
            application_id: id,
            ..Default::default()
        };
        assert_eq!(backend.permission(false), Ok(Permission::NotDetermined));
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
