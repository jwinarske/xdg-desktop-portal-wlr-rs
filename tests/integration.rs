use xdg_desktop_portal_wlr_rs::Portal;

#[tokio::test]
async fn test_portal_screenshot() {
    let portal = Portal::new();
    let result = portal.screenshot().await;
    
    assert!(result.is_ok());
    let data = result.unwrap();
    assert!(!data.is_empty());
    assert_eq!(data, "screenshot_data_stub");
}

#[tokio::test]
async fn test_portal_screencast() {
    let mut portal = Portal::new();
    let result = portal.screencast().await;
    
    assert!(result.is_ok());
    let session_id = result.unwrap();
    assert!(!session_id.is_empty());
    assert!(session_id.starts_with("session_"));
}

#[tokio::test]
async fn test_portal_list_sessions() {
    let mut portal = Portal::new();
    
    // Initially empty
    let sessions = portal.list_sessions().await.unwrap();
    assert_eq!(sessions.len(), 0);
    
    // After creating a session
    portal.screencast().await.unwrap();
    let sessions = portal.list_sessions().await.unwrap();
    assert_eq!(sessions.len(), 1);
}

#[tokio::test]
async fn test_portal_select_source() {
    let portal = Portal::new();
    let result = portal.select_source("test_source").await;
    
    assert!(result.is_ok());
    let selected = result.unwrap();
    assert!(!selected.is_empty());
    assert_eq!(selected, "selected_source_test_source");
}

#[tokio::test]
async fn test_portal_stop_session() {
    let mut portal = Portal::new();
    
    // Create a session
    let session_id = portal.screencast().await.unwrap();
    assert_eq!(portal.list_sessions().await.unwrap().len(), 1);
    
    // Stop the session
    let result = portal.stop_session(&session_id).await;
    assert!(result.is_ok());
    
    // Verify session was removed
    let sessions = portal.list_sessions().await.unwrap();
    assert_eq!(sessions.len(), 0);
}

#[tokio::test]
async fn test_portal_multiple_sessions() {
    let mut portal = Portal::new();
    
    // Create multiple sessions
    let session1 = portal.screencast().await.unwrap();
    let session2 = portal.screencast().await.unwrap();
    let session3 = portal.screencast().await.unwrap();
    
    assert_ne!(session1, session2);
    assert_ne!(session2, session3);
    
    let sessions = portal.list_sessions().await.unwrap();
    assert_eq!(sessions.len(), 3);
    
    // Stop one session
    portal.stop_session(&session2).await.unwrap();
    let sessions = portal.list_sessions().await.unwrap();
    assert_eq!(sessions.len(), 2);
    assert!(sessions.contains(&session1));
    assert!(!sessions.contains(&session2));
    assert!(sessions.contains(&session3));
}
