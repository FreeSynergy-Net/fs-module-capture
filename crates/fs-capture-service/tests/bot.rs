//! A bot connection gets no picture bytes and no `capture.list`, a person on the same folder does.
//!
//! Pattern: Specification test over the capability the module hands a connection (in process, no socket).

use capnp::capability::FromClientHook as _;
use fs_capture_service::{COMMAND_LIST, PICTURE_FIELD, build, device_owner};
use fs_interfaces::formsource_capnp::form_source;
use fs_interfaces::module::Actor;
use fs_module_capture::{Image, Kind, Session};
use fs_rpc::{Caller, PerConnection, Start};

async fn blob_answers(client: &form_source::Client, record: &str) -> bool {
    let mut request = client.blob_request();
    request.get().set_record(record);
    request.get().set_field(PICTURE_FIELD);
    request.send().promise.await.is_ok()
}

async fn list_answers(client: &form_source::Client) -> bool {
    let mut request = client.invoke_request();
    request.get().set_command(COMMAND_LIST);
    let response = request.send().promise.await.unwrap();
    !response.get().unwrap().get_failed()
}

#[test]
fn a_bot_connection_gets_neither_blob_nor_list() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = Session::open(dir.path()).unwrap();
    let image = Image::new(1, 1, vec![0, 0, 0, 255]).unwrap();
    let file = session
        .add_image(Kind::Window, "Editor", "ed", &image)
        .unwrap()
        .file;
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    tokio::task::LocalSet::new().block_on(&rt, async {
        for (actor, may) in [(Actor::Person, true), (Actor::Bot, false)] {
            let mut service =
                build(&Start::new(dir.path(), move |_: &Caller| actor).with_owner(device_owner()))
                    .unwrap();
            let client = service
                .bootstrap(&Caller::new("1000", None))
                .cast_to::<form_source::Client>();
            assert_eq!(blob_answers(&client, &file).await, may, "{actor:?}");
            assert_eq!(list_answers(&client).await, may, "{actor:?}");
        }
    });
}
