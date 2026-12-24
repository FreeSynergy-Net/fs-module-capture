//! The whole service over a real socket: list, picture bytes, and what it refuses.
//!
//! Pattern: Scenario test (the real `serve` in a thread, socket and folder in a temporary directory of this test).
#![cfg(unix)]

use std::ffi::OsString;
use std::path::Path;
use std::time::{Duration, Instant};

use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_kernel_service_shell::edge_way;
use fs_module_capture::{Image, Kind, Session};
use fs_module_capture_service::{FORM_TILES, serve_command};
use fs_rpc::{Reach, connect, stop_server};

async fn page_ids(
    client: &form_source::Client,
    form: &str,
    scope: &str,
) -> Result<Vec<String>, capnp::Error> {
    let mut request = client.page_request();
    request.get().set_form(form);
    request.get().set_scope(scope);
    let response = request.send().promise.await?;
    let records = response.get()?.get_page()?.get_records()?;
    records
        .iter()
        .map(|r| Ok(r.get_id()?.to_string()?))
        .collect()
}

async fn picture(client: &form_source::Client, record: &str) -> Result<Vec<u8>, capnp::Error> {
    let mut request = client.blob_request();
    request.get().set_record(record);
    request.get().set_field("file");
    let response = request.send().promise.await?;
    let blob = response.get()?.get_blob()?;
    let mut read = blob.read_request();
    read.get().set_offset(0);
    read.get().set_length(1 << 16);
    let data = read.send().promise.await?;
    Ok(data.get()?.get_data()?.to_vec())
}

async fn refused(client: &form_source::Client, command: &str) -> bool {
    let mut request = client.invoke_request();
    request.get().set_command(command);
    let response = request.send().promise.await.unwrap();
    response.get().unwrap().get_failed()
}

fn wait_for(socket: &Path) {
    let end = Instant::now() + Duration::from_secs(20);
    while !socket.exists() {
        assert!(Instant::now() < end, "no socket");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn lists_and_hands_out_the_pictures_and_nothing_else() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    let (socket, data) = (dir.path().join("c.sock"), dir.path().join("data"));
    let mut session = Session::open(&data).unwrap();
    let image = Image::new(1, 1, vec![0, 0, 0, 255]).unwrap();
    let entry = session
        .add_image(Kind::Window, "Editor", "ed", &image)
        .unwrap();
    std::fs::write(dir.path().join("secret.png"), b"outside").unwrap();
    std::fs::write(data.join("unlisted.png"), b"unlisted").unwrap();

    let args: Vec<OsString> = vec![
        "serve".into(),
        "--socket".into(),
        socket.clone().into(),
        "--data".into(),
        data.clone().into(),
    ];
    let thread = std::thread::spawn(move || serve_command(args));
    wait_for(&socket);

    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    tokio::task::LocalSet::new().block_on(&rt, async {
        let reach = Reach::named(edge_way(), socket.to_str().unwrap());
        let connection = connect::<form_source::Client>(&reach).await.unwrap();
        let client = &connection.client;
        assert_eq!(
            page_ids(client, FORM_TILES, "all").await.unwrap(),
            vec![entry.file.clone()]
        );
        assert!(page_ids(client, "rows@1.0.0", "all").await.is_err());
        assert!(page_ids(client, FORM_TILES, "other").await.is_err());
        let bytes = picture(client, &entry.file).await.unwrap();
        assert!(bytes.starts_with(b"\x89PNG"));
        for bad in ["../secret.png", "unlisted.png", "index.tsv", ""] {
            assert!(
                picture(client, bad).await.is_err(),
                "{bad:?} was handed out"
            );
        }
        // a picture swapped for a link is not followed
        std::fs::remove_file(data.join(&entry.file)).unwrap();
        std::os::unix::fs::symlink(dir.path().join("secret.png"), data.join(&entry.file)).unwrap();
        assert!(picture(client, &entry.file).await.is_err());
        for command in [
            "capture.shot",
            "capture.delete",
            "capture.zip",
            "capture.windows",
        ] {
            assert!(refused(client, command).await, "{command} was run");
        }
        assert!(!refused(client, "capture.list").await);
        stop_server(&reach).await.unwrap();
    });
    assert_eq!(thread.join().unwrap(), 0);
    assert_eq!(Session::open(&data).unwrap().entries().len(), 1);
}
