use std::io::{Read, Write};

use deviceforge_adb::AdbClient;
use deviceforge_core::{Error, NullReporter};
use deviceforge_testing::adb::{read_request, write_fail, write_okay, write_payload};
use deviceforge_testing::ScriptedServer;

#[test]
fn reads_server_version() {
    let server = ScriptedServer::spawn_once(|mut stream| {
        assert_eq!(read_request(&mut stream).unwrap(), "host:version");
        write_okay(&mut stream).unwrap();
        write_payload(&mut stream, "0029").unwrap();
    })
    .unwrap();

    let client = AdbClient::with_addr(server.addr());
    assert_eq!(client.version().unwrap(), 0x29);
    server.join();
}

#[test]
fn parses_devices_from_local_server() {
    let server = ScriptedServer::spawn_once(|mut stream| {
        assert_eq!(read_request(&mut stream).unwrap(), "host:devices-l");
        write_okay(&mut stream).unwrap();
        write_payload(
            &mut stream,
            "R58M123ABC\tdevice product:beyond1 model:SM_G973F device:beyond1 transport_id:3\n",
        )
        .unwrap();
    })
    .unwrap();

    let client = AdbClient::with_addr(server.addr());
    let devices = client.devices().unwrap();
    assert_eq!(devices.len(), 1);
    assert_eq!(devices[0].model.as_deref(), Some("SM_G973F"));
    server.join();
}

#[test]
fn connects_and_disconnects_network_devices() {
    let server = ScriptedServer::spawn_once(|mut stream| {
        assert_eq!(
            read_request(&mut stream).unwrap(),
            "host:connect:192.168.1.20:5555"
        );
        write_okay(&mut stream).unwrap();
        write_payload(&mut stream, "connected to 192.168.1.20:5555").unwrap();
    })
    .unwrap();

    let client = AdbClient::with_addr(server.addr());
    assert_eq!(
        client.connect_to("192.168.1.20:5555").unwrap(),
        "connected to 192.168.1.20:5555"
    );
    server.join();

    let server = ScriptedServer::spawn_once(|mut stream| {
        assert_eq!(
            read_request(&mut stream).unwrap(),
            "host:disconnect:192.168.1.20:5555"
        );
        write_okay(&mut stream).unwrap();
    })
    .unwrap();

    let client = AdbClient::with_addr(server.addr());
    client.disconnect("192.168.1.20:5555").unwrap();
    server.join();
}

#[test]
fn rejects_invalid_network_endpoint_without_connecting() {
    let client = AdbClient::with_addr("127.0.0.1:1".parse().unwrap());
    assert!(client.connect_to("not-an-endpoint").is_err());
}

#[test]
fn shell_v2_separates_streams_and_exit_code() {
    let server = ScriptedServer::spawn_once(|mut stream| {
        assert_eq!(read_request(&mut stream).unwrap(), "host:transport:SERIAL");
        write_okay(&mut stream).unwrap();
        assert_eq!(
            read_request(&mut stream).unwrap(),
            "shell,v2,raw:echo hello"
        );
        write_okay(&mut stream).unwrap();

        stream.write_all(&[1]).unwrap();
        stream.write_all(&6u32.to_le_bytes()).unwrap();
        stream.write_all(b"hello\n").unwrap();

        stream.write_all(&[2]).unwrap();
        stream.write_all(&4u32.to_le_bytes()).unwrap();
        stream.write_all(b"err\n").unwrap();

        stream.write_all(&[3]).unwrap();
        stream.write_all(&1u32.to_le_bytes()).unwrap();
        stream.write_all(&[7]).unwrap();
    })
    .unwrap();

    let client = AdbClient::with_addr(server.addr());
    let output = client.shell("SERIAL", "echo hello").unwrap();
    assert_eq!(output.stdout, "hello\n");
    assert_eq!(output.stderr, "err\n");
    assert_eq!(output.exit_code, Some(7));
    server.join();
}

#[test]
fn server_fail_is_a_transport_error() {
    let server = ScriptedServer::spawn_once(|mut stream| {
        let _ = read_request(&mut stream).unwrap();
        write_fail(&mut stream, "device offline").unwrap();
    })
    .unwrap();

    let client = AdbClient::with_addr(server.addr());
    let error = client.version().unwrap_err();
    assert!(matches!(error, Error::Transport(_)));
    assert!(error.to_string().contains("device offline"));
    server.join();
}

#[test]
fn closed_connection_is_reported() {
    let server = ScriptedServer::spawn_once(|_stream| {}).unwrap();
    let client = AdbClient::with_addr(server.addr());
    assert!(client.version().is_err());
    server.join();
}

#[test]
fn push_streams_file_over_sync() {
    let directory = tempfile::tempdir().unwrap();
    let local = directory.path().join("payload.bin");
    std::fs::write(&local, b"deviceforge").unwrap();

    let server = ScriptedServer::spawn_once(|mut stream| {
        assert_eq!(read_request(&mut stream).unwrap(), "host:transport:SERIAL");
        write_okay(&mut stream).unwrap();
        assert_eq!(read_request(&mut stream).unwrap(), "sync:");
        write_okay(&mut stream).unwrap();

        let mut id = [0u8; 4];
        stream.read_exact(&mut id).unwrap();
        assert_eq!(&id, b"SEND");

        let mut length_bytes = [0u8; 4];
        stream.read_exact(&mut length_bytes).unwrap();
        let path_length = u32::from_le_bytes(length_bytes) as usize;
        let mut path = vec![0u8; path_length];
        stream.read_exact(&mut path).unwrap();
        assert_eq!(path, b"/data/local/tmp/payload.bin");

        let mut received = Vec::new();
        loop {
            stream.read_exact(&mut id).unwrap();
            match &id {
                b"DATA" => {
                    stream.read_exact(&mut length_bytes).unwrap();
                    let data_length = u32::from_le_bytes(length_bytes) as usize;
                    let mut data = vec![0u8; data_length];
                    stream.read_exact(&mut data).unwrap();
                    received.extend_from_slice(&data);
                }
                b"DONE" => {
                    let mut mtime = [0u8; 4];
                    stream.read_exact(&mut mtime).unwrap();
                    break;
                }
                _ => panic!("unexpected sync id"),
            }
        }
        assert_eq!(received, b"deviceforge");

        write_okay(&mut stream).unwrap();
        stream.write_all(&0u32.to_le_bytes()).unwrap();
    })
    .unwrap();

    let client = AdbClient::with_addr(server.addr());
    client
        .push(
            "SERIAL",
            &local,
            "/data/local/tmp/payload.bin",
            &NullReporter,
        )
        .unwrap();
    server.join();
}

#[test]
fn pull_writes_received_file() {
    let directory = tempfile::tempdir().unwrap();
    let local = directory.path().join("pulled.bin");

    let server = ScriptedServer::spawn_once(|mut stream| {
        assert_eq!(read_request(&mut stream).unwrap(), "host:transport:SERIAL");
        write_okay(&mut stream).unwrap();
        assert_eq!(read_request(&mut stream).unwrap(), "sync:");
        write_okay(&mut stream).unwrap();

        let mut id = [0u8; 4];
        stream.read_exact(&mut id).unwrap();
        assert_eq!(&id, b"RECV");
        let mut length = [0u8; 4];
        stream.read_exact(&mut length).unwrap();
        let length = u32::from_le_bytes(length) as usize;
        let mut path = vec![0u8; length];
        stream.read_exact(&mut path).unwrap();
        assert_eq!(path, b"/sdcard/pulled.bin");

        stream.write_all(b"DATA").unwrap();
        stream.write_all(&4u32.to_le_bytes()).unwrap();
        stream.write_all(b"data").unwrap();
        stream.write_all(b"DONE").unwrap();
    })
    .unwrap();

    let client = AdbClient::with_addr(server.addr());
    client
        .pull("SERIAL", "/sdcard/pulled.bin", &local, &NullReporter)
        .unwrap();
    assert_eq!(std::fs::read(&local).unwrap(), b"data");
    server.join();
}
