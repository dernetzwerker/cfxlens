//! Cfx server list schema (`master.proto`) and stream decoder.
//!
//! `/api/servers/streamRedir/` returns frames of `u32 LE length` + `master.Server`.

use std::collections::HashMap;

use prost::Message;

#[derive(Clone, PartialEq, Message)]
pub struct Player {
    #[prost(string, tag = "1")]
    pub name: String,
    #[prost(string, repeated, tag = "2")]
    pub identifiers: Vec<String>,
    #[prost(string, tag = "3")]
    pub endpoint: String,
    #[prost(int32, tag = "4")]
    pub ping: i32,
    #[prost(int32, tag = "5")]
    pub id: i32,
}

#[derive(Clone, PartialEq, Message)]
pub struct ServerData {
    #[prost(int32, tag = "1")]
    pub sv_maxclients: i32,
    #[prost(int32, tag = "2")]
    pub clients: i32,
    #[prost(int32, tag = "3")]
    pub protocol: i32,
    #[prost(string, tag = "4")]
    pub hostname: String,
    #[prost(string, tag = "5")]
    pub gametype: String,
    #[prost(string, tag = "6")]
    pub mapname: String,
    #[prost(string, repeated, tag = "8")]
    pub resources: Vec<String>,
    #[prost(string, tag = "9")]
    pub server: String,
    #[prost(message, repeated, tag = "10")]
    pub players: Vec<Player>,
    #[prost(int32, tag = "11")]
    pub icon_version: i32,
    #[prost(map = "string, string", tag = "12")]
    pub vars: HashMap<String, String>,
    #[prost(bool, tag = "16")]
    pub enhanced_host_support: bool,
    #[prost(int32, tag = "17")]
    pub upvote_power: i32,
    #[prost(string, repeated, tag = "18")]
    pub connect_end_points: Vec<String>,
    #[prost(int32, tag = "19")]
    pub burst_power: i32,
}

#[derive(Clone, PartialEq, Message)]
pub struct Server {
    #[prost(string, tag = "1")]
    pub end_point: String,
    #[prost(message, optional, tag = "2")]
    pub data: Option<ServerData>,
}

/// Real entries are a few KB; anything larger is broken or hostile.
pub const MAX_FRAME_LEN: usize = 8 * 1024 * 1024;
/// Memory guard.
pub const MAX_SERVERS: usize = 200_000;

/// Decodes the whole stream. Bad frames are skipped; an inconsistent length stops parsing.
pub fn decode_stream(buf: &[u8]) -> (Vec<Server>, usize) {
    let mut out = Vec::new();
    let mut skipped = 0usize;
    let mut off = 0usize;
    while off + 4 <= buf.len() && out.len() < MAX_SERVERS {
        let len = u32::from_le_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]]) as usize;
        off += 4;
        if len == 0 {
            continue;
        }
        if len > MAX_FRAME_LEN || len > buf.len() - off {
            skipped += 1;
            break;
        }
        match Server::decode(&buf[off..off + len]) {
            Ok(s) if s.data.is_some() && !s.end_point.is_empty() => out.push(s),
            _ => skipped += 1,
        }
        off += len;
    }
    (out, skipped)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(s: &Server) -> Vec<u8> {
        let body = s.encode_to_vec();
        let mut v = (body.len() as u32).to_le_bytes().to_vec();
        v.extend(body);
        v
    }

    #[test]
    fn roundtrip_stream() {
        let mut vars = HashMap::new();
        vars.insert("locale".into(), "de-DE".into());
        let s = Server {
            end_point: "abc123".into(),
            data: Some(ServerData {
                hostname: "^2Test".into(),
                clients: 5,
                sv_maxclients: 64,
                vars,
                connect_end_points: vec!["1.2.3.4:30120".into()],
                ..Default::default()
            }),
        };
        let mut buf = frame(&s);
        buf.extend(frame(&s));
        let (list, skipped) = decode_stream(&buf);
        assert_eq!(list.len(), 2);
        assert_eq!(skipped, 0);
        assert_eq!(list[0], s);
    }

    #[test]
    fn rejects_bogus_length() {
        let mut buf = u32::MAX.to_le_bytes().to_vec();
        buf.extend([1, 2, 3]);
        let (list, skipped) = decode_stream(&buf);
        assert!(list.is_empty());
        assert_eq!(skipped, 1);
    }

    #[test]
    fn garbage_does_not_panic() {
        let garbage: Vec<u8> = (0..10_000u32).map(|i| (i.wrapping_mul(2654435761) >> 13) as u8).collect();
        let _ = decode_stream(&garbage);
    }
}
