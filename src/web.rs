use crate::*;
use std::sync::Arc;

pub struct Web {
    registry: Arc<Registry>,
    lab: Option<Lab>,
    cache: Option<SessionCache>,
    reply: String,
}

#[derive(Serialize)]
struct Refused<'a> {
    error: &'a str,
}

impl Web {
    fn say(&mut self, text: String) -> usize {
        self.reply = text;
        self.reply.len()
    }

    fn refuse(&mut self, error: &str) -> usize {
        self.say(encode(&Refused { error }))
    }

    #[cfg(feature = "standalone")]
    fn open(&mut self, log: &[u8], loadout: &[u8]) -> Result<String, Fault> {
        self.lab = None;
        self.cache = None;
        let log = Doc::parse(log)?;
        let loadout = Doc::parse(loadout)?;
        let analysis = Analysis::build(&self.registry, log.root(), loadout.root())?;
        let lab = Lab::open_shared(analysis, self.registry.clone());
        let Some(n) = lab.agent_at("") else {
            return Err(Fault::NotALog(NO_HITS.to_string()));
        };
        let text = encode(&lab.view(n, lab.worn_picks(n)));
        self.lab = Some(lab);
        Ok(text)
    }

    fn open_site(&mut self, log: &[u8], team: &[u8]) -> Result<(), Fault> {
        self.lab = None;
        self.cache = None;
        let log = Doc::parse(log)?;
        let team = Doc::parse(team)?;
        let analysis = Analysis::build_site(&self.registry, log.root(), team.root())?;
        let lab = Lab::open_shared(analysis, self.registry.clone());
        if lab.a.actors.iter().all(|m| m.hits.is_empty()) {
            return Err(Fault::NotALog("no Agent has a hit in this log".to_string()));
        }
        self.cache = Some(SessionCache::new(&lab));
        self.lab = Some(lab);
        Ok(())
    }
}

unsafe fn bytes<'a>(at: *const u8, len: usize) -> &'a [u8] {
    unsafe { std::slice::from_raw_parts(at, len) }
}

#[unsafe(no_mangle)]
pub extern "C" fn lab_alloc(len: usize) -> *mut u8 {
    Box::into_raw(vec![0u8; len].into_boxed_slice()).cast()
}

/// # Safety
/// `at` and `len` come from one `lab_alloc` call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lab_release(at: *mut u8, len: usize) {
    drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(at, len)) });
}

#[unsafe(no_mangle)]
pub extern "C" fn lab_new() -> *mut Web {
    Box::into_raw(Box::new(Web { registry: Arc::new(Registry::empty()), lab: None, cache: None, reply: String::new() }))
}

/// # Safety
/// `web` comes from `lab_new`; `name` and `file` are readable for their lengths.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lab_data(web: *mut Web, name: *const u8, name_len: usize, file: *const u8, file_len: usize) -> usize {
    let (web, name, file) = unsafe { (&mut *web, bytes(name, name_len), bytes(file, file_len)) };
    match Arc::make_mut(&mut web.registry).add(&String::from_utf8_lossy(name), file) {
        Ok(()) => 0,
        Err(_) => web.refuse("the data did not load"),
    }
}

/// # Safety
/// `web` comes from `lab_new`; `log` and `loadout` are readable for their lengths.
#[cfg(feature = "standalone")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lab_open(web: *mut Web, log: *const u8, log_len: usize, loadout: *const u8, loadout_len: usize) -> usize {
    let (web, log, loadout) = unsafe { (&mut *web, bytes(log, log_len), bytes(loadout, loadout_len)) };
    match web.open(log, loadout) {
        Ok(text) => web.say(text),
        Err(Fault::NotALog(why)) => web.refuse(&why),
        Err(_) => web.refuse("not valid JSON"),
    }
}

/// # Safety
/// `web` comes from `lab_new`; `log` and `team` are readable for their lengths.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lab_open_site(web: *mut Web, log: *const u8, log_len: usize, team: *const u8, team_len: usize) -> usize {
    let (web, log, team) = unsafe { (&mut *web, bytes(log, log_len), bytes(team, team_len)) };
    match web.open_site(log, team) {
        Ok(()) => 0,
        Err(Fault::NotALog(why)) => web.refuse(&why),
        Err(_) => web.refuse("not valid JSON"),
    }
}

/// # Safety
/// `web` comes from `lab_new`; `agent` is readable for its length.
#[cfg(feature = "standalone")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lab_view(
    web: *mut Web,
    agent: *const u8,
    agent_len: usize,
    worn: u32,
    mindscape: usize,
    engine: usize,
    refine: usize,
    four: usize,
    two: usize,
) -> usize {
    let (web, agent) = unsafe { (&mut *web, bytes(agent, agent_len)) };
    let text = web.lab.as_ref().and_then(|lab| {
        let n = lab.agent_at(&String::from_utf8_lossy(agent))?;
        let picks = if worn != 0 { lab.worn_picks(n) } else { Picks { mindscape, engine, refine, four, two } };
        Some(encode(&lab.view(n, picks)))
    });
    match text {
        Some(text) => web.say(text),
        None => web.refuse("choose a combat log first"),
    }
}

/// # Safety
/// `web` comes from `lab_new`; `agent` is readable for its length.
#[cfg(feature = "standalone")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lab_best(
    web: *mut Web,
    agent: *const u8,
    agent_len: usize,
    mindscape: usize,
    engine: usize,
    refine: usize,
    four: usize,
    two: usize,
    subs: usize,
    candidate: usize,
) -> usize {
    let (web, agent) = unsafe { (&mut *web, bytes(agent, agent_len)) };
    let text = web.lab.as_ref().and_then(|lab| {
        let n = lab.agent_at(&String::from_utf8_lossy(agent))?;
        Some(encode(&lab.best(n, Picks { mindscape, engine, refine, four, two }, [Subs::Worn, Subs::Crit, Subs::All][subs.min(2)], Some(candidate))))
    });
    match text {
        Some(text) => web.say(text),
        None => web.refuse("choose a combat log first"),
    }
}

/// # Safety
/// `web` comes from `lab_new`; `ask` is readable for its length.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lab_ask(web: *mut Web, ask: *const u8, ask_len: usize) -> usize {
    let (web, ask) = unsafe { (&mut *web, bytes(ask, ask_len)) };
    match (&web.lab, Doc::parse(ask)) {
        (Some(lab), Ok(ask)) => {
            let cache = web.cache.get_or_insert_with(|| SessionCache::new(lab));
            let text = lab.answer_with(ask.root(), cache);
            web.say(text)
        }
        (None, _) => web.refuse("choose a combat log first"),
        (_, Err(_)) => web.refuse("not valid JSON"),
    }
}

/// # Safety
/// `web` comes from `lab_new`; `out` is writable for `len` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lab_reply(web: *const Web, out: *mut u8, len: usize) {
    let (web, out) = unsafe { (&*web, std::slice::from_raw_parts_mut(out, len)) };
    let n = len.min(web.reply.len());
    out[..n].copy_from_slice(&web.reply.as_bytes()[..n]);
}
