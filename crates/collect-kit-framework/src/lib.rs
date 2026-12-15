//! A native host implements ports, never the sequence of a collection operation.
//! Browser, edge and mobile hosts can await an effect and resume this same session.
#![forbid(unsafe_code)]
use collect_kit_core as core;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub const CONTRACT_VERSION: u16 = 1;
pub const COMMANDS: &str = include_str!("../../../contracts/v1/commands.json");

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Request {
    version: u16,
    command: Command,
}

#[derive(Deserialize)]
#[serde(tag = "name", rename_all_fields = "camelCase", deny_unknown_fields)]
enum Command {
    #[serde(rename = "organization.create")]
    Organization { organization: core::Organization },
    #[serde(rename = "collection.create")]
    Create { collection: core::Collection },
    #[serde(rename = "collection.transition")]
    Transition {
        organization_id: String,
        collection_id: String,
        status: core::Status,
    },
    #[serde(rename = "submission.submit")]
    Submit {
        organization_id: String,
        collection_id: String,
        round_id: String,
        submission_id: String,
        answers: core::Answers,
        #[serde(default)]
        receipt: bool,
    },
    #[serde(rename = "collection.progress")]
    Progress {
        organization_id: String,
        collection_id: String,
        round_id: String,
    },
    #[serde(rename = "collection.export")]
    Export {
        organization_id: String,
        collection_id: String,
        round_id: String,
    },
}
impl Command {
    fn org(&self) -> &str {
        match self {
            Self::Organization { organization } => &organization.id,
            Self::Create { collection } => &collection.organization_id,
            Self::Submit {
                organization_id, ..
            }
            | Self::Transition {
                organization_id, ..
            }
            | Self::Progress {
                organization_id, ..
            }
            | Self::Export {
                organization_id, ..
            } => organization_id,
        }
    }
    fn collection_id(&self) -> Option<&str> {
        match self {
            Self::Submit { collection_id, .. }
            | Self::Transition { collection_id, .. }
            | Self::Progress { collection_id, .. }
            | Self::Export { collection_id, .. } => Some(collection_id),
            _ => None,
        }
    }
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Principal {
    person_id: String,
    can_manage: bool,
    can_submit: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Snapshot {
    revision: String,
    collection: core::Collection,
}

#[derive(Deserialize)]
#[serde(tag = "status", rename_all = "lowercase", deny_unknown_fields)]
enum Reply {
    Ok { id: u32, value: Value },
    Error { id: u32, code: PortError },
}
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PortError {
    NotFound,
    Forbidden,
    Conflict,
    Unavailable,
}
impl Reply {
    fn id(&self) -> u32 {
        match self {
            Self::Ok { id, .. } | Self::Error { id, .. } => *id,
        }
    }
}
#[derive(Clone, Copy)]
enum Stage {
    Initial,
    Identity,
    NewRecord,
    Clock,
    Collection,
    Objects,
    Transition,
    Commit,
    Receipt,
    Scan,
    End,
}

pub struct Session {
    cmd: Option<Command>,
    stage: Stage,
    seq: u32,
    emitted: Value,
    person: String,
    time: i64,
    snapshot: Option<Snapshot>,
    submission: Option<core::Submission>,
    objects: BTreeMap<String, u64>,
}
fn code(err: core::Error) -> String {
    serde_json::to_value(err)
        .unwrap()
        .as_str()
        .unwrap()
        .to_owned()
}
fn failure(code: &str) -> Value {
    json!({"version":1,"status":"error","code":code})
}
impl Session {
    /// Keep this object inside the trusted host (never accept serialized state).
    pub fn begin(request: &str) -> Self {
        let mut self_ = Self {
            cmd: None,
            stage: Stage::Initial,
            seq: 0,
            emitted: Value::Null,
            person: String::new(),
            time: 0,
            snapshot: None,
            submission: None,
            objects: BTreeMap::new(),
        };
        let value = match serde_json::from_str::<Request>(request) {
            Ok(req) if req.version == CONTRACT_VERSION => {
                self_.cmd = Some(req.command);
                self_.step(Value::Null)
            }
            Ok(_) => Err("UNSUPPORTED_VERSION".into()),
            Err(_) => Err("INVALID_REQUEST".into()),
        };
        self_.update(value);
        self_
    }
    /// Idempotent read; only resume advances the lifecycle.
    pub fn current(&self) -> String {
        self.emitted.to_string()
    }
    /// Accept exactly the pending effect's ID. Malformed or mismatched replies
    /// abort before further effects; terminal responses are stable on reread.
    pub fn resume(&mut self, reply: &str) -> String {
        if matches!(self.stage, Stage::End) {
            return self.current();
        }
        let out = match serde_json::from_str::<Reply>(reply) {
            Ok(r) if r.id() == self.seq => match r {
                Reply::Ok { value, .. } => self.step(value),
                Reply::Error { .. } if matches!(self.stage, Stage::Receipt) => {
                    self.finished_submission(false)
                }
                Reply::Error { code, .. } => Err(serde_json::to_value(code)
                    .unwrap()
                    .as_str()
                    .unwrap()
                    .to_owned()),
            },
            // Once the store has acknowledged a durable commit, even a malformed
            // receipt reply must not invite callers to repeat the submission.
            _ if matches!(self.stage, Stage::Receipt) => self.finished_submission(false),
            _ => Err("INVALID_PORT_REPLY".into()),
        };
        self.update(out);
        self.current()
    }
    fn update(&mut self, result: Result<Value, String>) {
        self.emitted = match result {
            Ok(v) => v,
            Err(e) => {
                self.stage = Stage::End;
                failure(&e)
            }
        }
    }
    fn effect(
        &mut self,
        stage: Stage,
        port: &str,
        method: &str,
        args: Value,
    ) -> Result<Value, String> {
        self.stage = stage;
        self.seq += 1;
        Ok(
            json!({"version":1,"status":"effect","effect":{"id":self.seq,"port":port,"method":method,"args":args}}),
        )
    }
    fn done(&mut self, value: Value) -> Result<Value, String> {
        self.stage = Stage::End;
        Ok(json!({"version":1,"status":"ok","value":value}))
    }
    fn finished_submission(&mut self, receipt_queued: bool) -> Result<Value, String> {
        self.done(json!({"submission":self.submission,"receiptQueued":receipt_queued}))
    }
    fn load(&mut self) -> Result<Value, String> {
        let cmd = self.cmd.as_ref().unwrap();
        self.effect(
            Stage::Collection,
            "records",
            "collection.get",
            json!({"organizationId":cmd.org(),"collectionId":cmd.collection_id()}),
        )
    }
    fn commit(&mut self) -> Result<Value, String> {
        let s = self.snapshot.as_ref().unwrap();
        self.effect(
            Stage::Commit,
            "records",
            "submission.insert",
            json!({"organizationId":s.collection.organization_id,
            "ifCollectionRevision":s.revision,"submission":self.submission}),
        )
    }
    fn step(&mut self, value: Value) -> Result<Value, String> {
        let cmd = self.cmd.as_ref().unwrap();
        match self.stage {
            Stage::Initial => {
                if cmd.org().trim().is_empty()
                    || cmd.collection_id().is_some_and(|id| id.trim().is_empty())
                {
                    return Err("INVALID_REQUEST".into());
                }
                self.effect(
                    Stage::Identity,
                    "identity",
                    "resolve",
                    json!({"organizationId":cmd.org()}),
                )
            }
            Stage::Identity => {
                let p: Principal =
                    serde_json::from_value(value).map_err(|_| "INVALID_PORT_REPLY")?;
                if p.person_id.trim().is_empty()
                    || !(if matches!(cmd, Command::Submit { .. }) {
                        p.can_submit
                    } else {
                        p.can_manage
                    })
                {
                    return Err("FORBIDDEN".into());
                }
                self.person = p.person_id;
                match cmd {
                    Command::Organization { organization } => {
                        core::validate_organization(organization).map_err(code)?;
                        self.effect(
                            Stage::NewRecord,
                            "records",
                            "organization.insert",
                            json!({"organization":organization}),
                        )
                    }
                    Command::Create { collection } => {
                        core::validate_collection(collection).map_err(code)?;
                        self.effect(
                            Stage::NewRecord,
                            "records",
                            "collection.insert",
                            json!({"collection":collection}),
                        )
                    }
                    Command::Submit { .. } => {
                        self.effect(Stage::Clock, "clock", "receivedAt", json!({}))
                    }
                    _ => self.load(),
                }
            }
            Stage::NewRecord => {
                unit(&value)?;
                match cmd {
                    Command::Organization { organization } => self.done(json!(organization)),
                    Command::Create { collection } => self.done(json!(collection)),
                    _ => unreachable!(),
                }
            }
            Stage::Clock => {
                self.time = value.as_i64().ok_or("INVALID_PORT_REPLY")?;
                self.load()
            }
            Stage::Collection => {
                let s: Snapshot =
                    serde_json::from_value(value).map_err(|_| "INVALID_PORT_REPLY")?;
                if Some(s.collection.id.as_str()) != cmd.collection_id()
                    || s.collection.organization_id != cmd.org()
                    || s.revision.is_empty()
                {
                    return Err("INVALID_PORT_REPLY".into());
                }
                self.snapshot = Some(s);
                let snap = self.snapshot.as_ref().unwrap();
                match cmd{
                    Command::Transition {status,..} => {
                        let next = core::transition(&snap.collection,status.clone()).map_err(code)?;
                        if next.status == snap.collection.status {
                            return self.done(json!({"collection":next,"changed":false}));
                        }
                        let args = json!({"organizationId":next.organization_id,"collectionId":next.id,
                            "ifCollectionRevision":snap.revision,"status":next.status});
                        // Retain the exact candidate until a scoped CAS acknowledges it.
                        self.snapshot.as_mut().unwrap().collection=next;
                        self.effect(Stage::Transition,"records","collection.setStatus",args)
                    }
                    Command::Submit{round_id,submission_id,answers,..}=>{
                        let r=core::submit(&snap.collection,round_id,submission_id,&self.person,self.time,answers.clone()).map_err(code)?;
                        for f in &r.fields {
                            if matches!(f.kind,core::FieldKind::File{..}){
                                if let Some(arr)=r.answers.get(&f.id).and_then(Value::as_array) {
                                    for a in arr{let a:core::Attachment=serde_json::from_value(a.clone()).map_err(|_|"INVALID_ANSWERS")?;
                                        if self.objects.insert(a.object_id,a.size).is_some_and(|s|s!=a.size){return Err("INVALID_ANSWERS".into())}
                                    }
                                }
                            }
                        }
                        self.submission=Some(r);
                        if self.objects.is_empty(){self.commit()}else{
                            self.effect(Stage::Objects,"objects","inspectOwned",json!({"organizationId":cmd.org(),
                                "collectionId":snap.collection.id,"personId":self.person,"objectIds":self.objects.keys().collect::<Vec<_>>()}))
                        }
                    }
                    Command::Progress{round_id,..}|Command::Export{round_id,..}=>{
                        self.effect(Stage::Scan,"records","submission.list",json!({"organizationId":cmd.org(),
                            "collectionId":snap.collection.id,"roundId":round_id,"ifCollectionRevision":snap.revision}))
                    }
                    _=>unreachable!()
                }
            }
            Stage::Transition => {
                unit(&value)?;
                self.done(
                    json!({"collection":self.snapshot.as_ref().unwrap().collection,"changed":true}),
                )
            }
            Stage::Objects => {
                let seen: BTreeMap<String, u64> =
                    serde_json::from_value(value).map_err(|_| "INVALID_PORT_REPLY")?;
                if seen != self.objects {
                    return Err("OBJECT_MISMATCH".into());
                }
                self.commit()
            }
            Stage::Commit => {
                unit(&value)?;
                if let Command::Submit {
                    receipt: true,
                    submission_id,
                    round_id,
                    ..
                } = cmd
                {
                    self.effect(Stage::Receipt,"mail","enqueueReceiptOnce",json!({"organizationId":cmd.org(),
                        "collectionId":cmd.collection_id(),"roundId":round_id,"submissionId":submission_id,"personId":self.person}))
                } else {
                    self.finished_submission(false)
                }
            }
            Stage::Receipt => {
                if value.is_null() {
                    self.finished_submission(true)
                } else {
                    self.finished_submission(false)
                }
            }
            Stage::Scan => {
                let rows: Vec<core::Submission> =
                    serde_json::from_value(value).map_err(|_| "INVALID_PORT_REPLY")?;
                let c = &self.snapshot.as_ref().unwrap().collection;
                let result = match cmd {
                    Command::Progress { round_id, .. } => {
                        json!(core::progress(c, round_id, &rows).map_err(code)?)
                    }
                    Command::Export { round_id, .. } => {
                        json!(core::export(c, round_id, &rows).map_err(code)?)
                    }
                    _ => unreachable!(),
                };
                self.done(result)
            }
            Stage::End => unreachable!(),
        }
    }
}
fn unit(v: &Value) -> Result<(), String> {
    if v.is_null() {
        Ok(())
    } else {
        Err("INVALID_PORT_REPLY".into())
    }
}

/// Native CLI adapters only implement effects; command dispatch and the
/// lifecycle live here. Async adapters should instead use Session directly.
pub type PortResult = Result<Value, PortError>;
pub trait Ports {
    fn identity(&mut self, method: &str, args: &Value) -> PortResult;
    fn records(&mut self, method: &str, args: &Value) -> PortResult;
    fn objects(&mut self, method: &str, args: &Value) -> PortResult;
    fn clock(&mut self, method: &str, args: &Value) -> PortResult;
    fn mail(&mut self, method: &str, args: &Value) -> PortResult;
}
pub fn dispatch(request: &str, ports: &mut impl Ports) -> String {
    let mut s = Session::begin(request);
    while let Some(e) = s.emitted.get("effect").cloned() {
        let method = e["method"].as_str().unwrap();
        let args = &e["args"];
        let value = match e["port"].as_str().unwrap() {
            "identity" => ports.identity(method, args),
            "records" => ports.records(method, args),
            "objects" => ports.objects(method, args),
            "clock" => ports.clock(method, args),
            "mail" => ports.mail(method, args),
            _ => unreachable!("framework emitted an unknown port"),
        };
        let reply = match value {
            Ok(value) => json!({"id":e["id"],"status":"ok","value":value}),
            Err(code) => json!({"id":e["id"],"status":"error","code":code}),
        };
        s.resume(&reply.to_string());
    }
    s.current()
}
