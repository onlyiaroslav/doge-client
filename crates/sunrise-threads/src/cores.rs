//! Doge Client's Smart Cores: which of a phone's cores the game's threads may run on.
//!
//! A phone has cores of two or three speeds. Android moves a thread between them by its load, and
//! a frame or a tick that begins on a slow core is late before it is moved. With Smart Cores the
//! threads a frame waits for ([`Role::Main`]: rendering, the world's ticks) keep off the slow
//! cores, and the workers ([`Role::Helper`]: chunks, light) leave the fastest core free. No thread
//! is held to a single core: Android still chooses among the ones left, and rests the others.
//!
//! Off, and on a machine whose cores are all alike, no thread is ever touched.

/// What a thread is to a frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Main,
    Helper,
}

/// The cores each role may use, by number; `None` for all of them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Plan {
    main: Option<Vec<usize>>,
    helper: Option<Vec<usize>>,
}

/// How fast each core is beside the fastest, and the share of it under which one counts as slow.
struct Speeds {
    of: Vec<u64>,
    slow: f64,
}

/// The kernel's own measure (`cpu_capacity`) tells a small core's design, where the clock alone
/// makes it look better than it is.
const SLOW_CAPACITY: f64 = 0.6;
const SLOW_CLOCK: f64 = 0.8;

impl Speeds {
    fn plan(&self) -> Plan {
        let (Some(&top), Some(&least)) = (self.of.iter().max(), self.of.iter().min()) else {
            return Plan::default();
        };
        if top == least || self.of.len() < 4 {
            return Plan::default();
        }
        let line = top as f64 * self.slow;
        let fast: Vec<usize> = (0..self.of.len())
            .filter(|&i| self.of[i] as f64 >= line)
            .collect();
        let best = self.of.iter().rposition(|&s| s == top);
        Plan {
            // Rendering and the ticks run at once: one fast core for both would be worse.
            main: (fast.len() >= 2 && fast.len() < self.of.len()).then_some(fast),
            helper: Some((0..self.of.len()).filter(|&i| Some(i) != best).collect()),
        }
    }
}

#[cfg(any(target_os = "linux", target_os = "android"))]
mod os {
    use super::{Plan, Role, SLOW_CAPACITY, SLOW_CLOCK, Speeds};
    use std::path::Path;
    use std::sync::{Mutex, OnceLock};

    /// The threads that said what they are, and whether Smart Cores is on.
    #[derive(Default)]
    struct State {
        on: bool,
        threads: Vec<(libc::pid_t, Role)>,
    }

    static STATE: Mutex<State> = Mutex::new(State {
        on: false,
        threads: Vec::new(),
    });

    fn state() -> std::sync::MutexGuard<'static, State> {
        STATE.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Forgets its thread as it ends: the system gives its number to another.
    struct Registered(libc::pid_t);
    impl Drop for Registered {
        fn drop(&mut self) {
            state().threads.retain(|t| t.0 != self.0);
        }
    }

    thread_local! {
        static REGISTERED: std::cell::OnceCell<Registered> = const { std::cell::OnceCell::new() };
    }

    pub(super) fn speeds(root: &Path) -> Option<Speeds> {
        let read = |file: &str| -> Option<Vec<u64>> {
            let of: Vec<u64> = (0..)
                .map(|i| root.join(format!("cpu{i}")))
                .take_while(|cpu| cpu.is_dir())
                .map(|cpu| {
                    std::fs::read_to_string(cpu.join(file))
                        .ok()?
                        .trim()
                        .parse()
                        .ok()
                })
                .collect::<Option<_>>()?;
            (!of.is_empty()).then_some(of)
        };
        read("cpu_capacity")
            .map(|of| (of, SLOW_CAPACITY))
            .or_else(|| read("cpufreq/cpuinfo_max_freq").map(|of| (of, SLOW_CLOCK)))
            .map(|(of, slow)| Speeds { of, slow })
    }

    fn plan() -> &'static Plan {
        static PLAN: OnceLock<Plan> = OnceLock::new();
        PLAN.get_or_init(|| {
            speeds(Path::new("/sys/devices/system/cpu"))
                .map(|s| s.plan())
                .unwrap_or_default()
        })
    }

    /// Lets thread `tid` run on `cores`, or on any (`None`). Android may refuse, where it keeps
    /// the game to other cores: the thread then stays as it was.
    pub(super) fn keep_to(tid: libc::pid_t, cores: Option<&[usize]>) -> bool {
        // SAFETY: `cpu_set_t` is plain bits, all of them clear when zeroed; the numbers set are
        // under its size, and the set outlives the call, which reads that size of it.
        unsafe {
            let mut set: libc::cpu_set_t = std::mem::zeroed();
            let most = 8 * size_of::<libc::cpu_set_t>();
            match cores {
                Some(cores) => {
                    for &core in cores.iter().filter(|&&c| c < most) {
                        libc::CPU_SET(core, &mut set);
                    }
                }
                None => (0..most).for_each(|core| libc::CPU_SET(core, &mut set)),
            }
            libc::sched_setaffinity(tid, size_of::<libc::cpu_set_t>(), &set) == 0
        }
    }

    fn place(tid: libc::pid_t, role: Role, on: bool) -> bool {
        let plan = plan();
        let cores = match role {
            Role::Main => &plan.main,
            Role::Helper => &plan.helper,
        };
        keep_to(tid, cores.as_deref().filter(|_| on))
    }

    pub(super) fn current(role: Role) {
        // SAFETY: gettid takes nothing and cannot fail.
        let tid = unsafe { libc::gettid() };
        let mut state = state();
        state.threads.retain(|t| t.0 != tid);
        state.threads.push((tid, role));
        // Also where the role allows every core: a thread starts on its parent's.
        if state.on {
            place(tid, role, true);
        }
        drop(state);
        REGISTERED.with(|r| {
            r.get_or_init(|| Registered(tid));
        });
    }

    pub(super) fn set_smart(on: bool) -> Option<String> {
        let mut state = state();
        if state.on == on {
            return None;
        }
        state.on = on;
        let took = (state.threads.iter())
            .filter(|&&(tid, role)| place(tid, role, on))
            .count();
        let all = state.threads.len();
        Some(format!("{on}, {took} of {all} threads, {:?}", plan()))
    }

    pub(super) fn offered() -> bool {
        *plan() != Plan::default()
    }

    #[cfg(test)]
    pub(super) fn registered() -> Vec<(libc::pid_t, Role)> {
        state().threads.clone()
    }
}

/// Called by a thread as it starts, with what it is.
pub fn current(role: Role) {
    #[cfg(any(target_os = "linux", target_os = "android"))]
    os::current(role);
    #[cfg(not(any(target_os = "linux", target_os = "android")))]
    let _ = role;
}

/// Turns Smart Cores on or off, for the threads there are and those to come. What it did, for the
/// log, where that changes anything.
pub fn set_smart(on: bool) -> Option<String> {
    #[cfg(any(target_os = "linux", target_os = "android"))]
    return os::set_smart(on);
    #[cfg(not(any(target_os = "linux", target_os = "android")))]
    {
        let _ = on;
        None
    }
}

/// Whether this machine has cores of different speeds, so that Smart Cores changes anything.
pub fn offered() -> bool {
    #[cfg(any(target_os = "linux", target_os = "android"))]
    return os::offered();
    #[cfg(not(any(target_os = "linux", target_os = "android")))]
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan(of: &[u64], slow: f64) -> Plan {
        Speeds {
            of: of.to_vec(),
            slow,
        }
        .plan()
    }

    #[test]
    fn frames_keep_off_the_slow_cores_and_workers_off_the_fastest() {
        // Four slow, three fast, one fastest: by clock (kHz) and by capacity.
        let khz = [1_800_000; 4]
            .into_iter()
            .chain([2_400_000; 3])
            .chain([2_500_000]);
        let clocks = plan(&khz.collect::<Vec<_>>(), SLOW_CLOCK);
        let capacity = plan(&[300, 300, 300, 300, 980, 980, 980, 1024], SLOW_CAPACITY);
        for plan in [clocks, capacity] {
            assert_eq!(plan.main, Some(vec![4, 5, 6, 7]));
            assert_eq!(plan.helper, Some(vec![0, 1, 2, 3, 4, 5, 6]));
        }
    }

    #[test]
    fn cores_alike_or_without_slow_ones_are_left_to_android() {
        assert_eq!(plan(&[1024; 8], SLOW_CAPACITY), Plan::default());
        assert_eq!(plan(&[], SLOW_CAPACITY), Plan::default());
        // Six fast and two faster: a frame may run on any.
        let khz = [3_530_000; 6].into_iter().chain([4_320_000; 2]);
        let two = plan(&khz.collect::<Vec<_>>(), SLOW_CLOCK);
        assert_eq!(two.main, None);
        assert_eq!(two.helper, Some((0..7).collect()));
        // One fast core is not enough for a frame and a tick together.
        assert_eq!(plan(&[300, 300, 300, 1024], SLOW_CAPACITY).main, None);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_thread_is_kept_to_its_cores_and_forgotten_when_it_ends() {
        let allowed = || {
            let status = std::fs::read_to_string("/proc/thread-self/status").unwrap();
            let line = status.lines().find(|l| l.starts_with("Cpus_allowed_list"));
            line.unwrap().split_once(':').unwrap().1.trim().to_owned()
        };
        let tid = std::thread::spawn(move || {
            let before = allowed();
            let first: usize = before
                .split([',', '-'])
                .next()
                .and_then(|n| n.parse().ok())
                .unwrap();
            // SAFETY: gettid takes nothing and cannot fail.
            let tid = unsafe { libc::gettid() };
            assert!(os::keep_to(tid, Some(&[first])));
            assert_eq!(allowed(), first.to_string());
            assert!(os::keep_to(tid, None));
            assert_eq!(allowed(), before);
            current(Role::Helper);
            assert!(os::registered().contains(&(tid, Role::Helper)));
            tid
        })
        .join()
        .unwrap();
        assert!(os::registered().iter().all(|t| t.0 != tid));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn the_speeds_are_read_from_capacity_first_then_the_clock() {
        let dir = std::env::temp_dir().join(format!("doge-cores-{}", std::process::id()));
        for i in 0..2 {
            let cpu = dir.join(format!("cpu{i}/cpufreq"));
            std::fs::create_dir_all(&cpu).unwrap();
            std::fs::write(cpu.join("cpuinfo_max_freq"), "1800000\n").unwrap();
        }
        assert_eq!(os::speeds(&dir).unwrap().of, [1_800_000; 2]);
        std::fs::write(dir.join("cpu0/cpu_capacity"), "300\n").unwrap();
        // One core without it: not half of each.
        assert_eq!(os::speeds(&dir).unwrap().of, [1_800_000; 2]);
        std::fs::write(dir.join("cpu1/cpu_capacity"), "1024\n").unwrap();
        assert_eq!(os::speeds(&dir).unwrap().of, [300, 1024]);
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(os::speeds(&dir).is_none());
    }
}
