use super::*;
use std::sync::mpsc;
struct Source;
impl crate::desktop::projects::DiscoverySource for Source {
    fn discover(
        &mut self,
        _: &str,
        _: &dyn Fn() -> bool,
    ) -> Result<Vec<DiscoveredJob>, ProjectsError> {
        Ok(vec![])
    }
}
#[test]
fn obsolete_results_and_closed_producers_do_not_replace_the_current_view() {
    let directory = tempfile::tempdir().unwrap();
    let mut editor = ControllerSettings::open(&directory.path().join("settings.json")).unwrap();
    editor.poll_projects();
    editor.name = "CI".into();
    editor.url = "https://ci.example/".into();
    editor.save().unwrap();
    let (worker, _keep_original_receiver) = DiscoveryWorker::spawn(Box::new(Source));
    let (publish, updates) = mpsc::channel();
    editor.attach_discovery((worker, updates));
    let (id, controller) = editor.expected_discovery.clone().unwrap();
    for (revision, url) in [
        (id - 1, controller.clone()),
        (id, "https://wrong.example/".into()),
    ] {
        publish
            .send(DiscoveryUpdate {
                id: revision,
                controller: url,
                result: Ok(vec![]),
            })
            .unwrap();
    }
    editor.poll_projects();
    assert!(editor.loading);
    publish
        .send(DiscoveryUpdate {
            id,
            controller: controller.clone(),
            result: Err(ProjectsError::Discovery(
                crate::jenkins::DiscoveryError::LimitExceeded,
            )),
        })
        .unwrap();
    editor.poll_projects();
    assert!(editor.discovery_error.is_some());
    publish
        .send(DiscoveryUpdate {
            id,
            controller: controller.clone(),
            result: Ok(vec![]),
        })
        .unwrap();
    editor.poll_projects();
    assert!(!editor.loading);
    editor.reload_projects();
    drop(publish);
    editor.poll_projects();
    assert!(!editor.loading);
    assert_eq!(
        editor.discovery_error,
        Some(ProjectsError::Worker(WorkerError::Closed))
    );
    editor.poll_projects();
    editor.stop_discovery();
    editor.join_discovery().unwrap();
}
