//! Défense en profondeur expérimentale pour scripts Python de confiance.
//! N'est pas une isolation suffisante pour exécuter du code hostile.
use landlock::{Access, AccessFs, PathBeneath, PathFd, Ruleset, RulesetAttr,
    RulesetCreatedAttr, RulesetStatus, ABI};
use std::io;
use std::path::Path;

fn ioerr<E: std::fmt::Display>(e: E) -> io::Error { io::Error::new(io::ErrorKind::Other, e.to_string()) }

/// Appelé dans l'enfant avant exec. Toute erreur provoque l'échec du spawn.
#[cfg(all(target_os="linux", target_arch="x86_64"))]
pub fn apply(script: &Path, fd: i32) -> io::Result<()> {
    // Ne pas fermer les FDs ici : Rust utilise un pipe pour signaler les erreurs de
    // pre_exec. Les marquer CLOEXEC et n'exempter que le proxy permet ce signalement.
    let r = unsafe { libc::syscall(libc::SYS_close_range, 3u32, u32::MAX, 4u32) };
    if r != 0 { return Err(io::Error::last_os_error()); }
    let f = unsafe { libc::fcntl(fd, libc::F_GETFD) };
    if f < 0 || unsafe { libc::fcntl(fd, libc::F_SETFD, f & !libc::FD_CLOEXEC) } < 0 { return Err(io::Error::last_os_error()); }

    // Limites conservatrices. Aucun fallback silencieux si non supporté.
    for (resource, soft, hard) in [(libc::RLIMIT_AS, 256*1024*1024, 256*1024*1024),
        (libc::RLIMIT_CPU, 2, 3), (libc::RLIMIT_CORE, 0, 0)] {
        let limit = libc::rlimit { rlim_cur: soft, rlim_max: hard };
        if unsafe { libc::setrlimit(resource, &limit) } != 0 { return Err(io::Error::last_os_error()); }
    }
    // ABI v2 : les opérations truncate/ftruncate non couvertes sont bloquées par seccomp.
    let abi = ABI::V2;
    let mut rules = Ruleset::default().handle_access(AccessFs::from_all(abi)).map_err(ioerr)?.create().map_err(ioerr)?;
    for root in ["/usr", "/lib", "/lib64", "/bin"] {
        if Path::new(root).is_dir() {
            let access = AccessFs::ReadFile | AccessFs::ReadDir | AccessFs::Execute;
            rules = rules.add_rule(PathBeneath::new(PathFd::new(root).map_err(ioerr)?, access)).map_err(ioerr)?;
        }
    }
    if Path::new("/etc/ld.so.cache").is_file() {
        rules = rules.add_rule(PathBeneath::new(PathFd::new("/etc/ld.so.cache").map_err(ioerr)?, AccessFs::ReadFile)).map_err(ioerr)?;
    }
    rules = rules.add_rule(PathBeneath::new(PathFd::new(script).map_err(ioerr)?, AccessFs::ReadFile)).map_err(ioerr)?;
    let status = rules.restrict_self().map_err(ioerr)?;
    if status.ruleset != RulesetStatus::FullyEnforced || !status.no_new_privs {
        return Err(io::Error::new(io::ErrorKind::Unsupported, "Landlock incomplet ou indisponible"));
    }
    install_seccomp()
}

#[cfg(not(all(target_os="linux", target_arch="x86_64")))]
pub fn apply(_script: &Path, _fd: i32) -> io::Result<()> {
    Err(io::Error::new(io::ErrorKind::Unsupported, "mode confiné disponible uniquement sur Linux x86_64"))
}

#[cfg(all(target_os="linux", target_arch="x86_64"))]
fn install_seccomp() -> io::Result<()> {
    // BPF classique; vérifie l'architecture et interdit les ABI x32. Ce filtre
    // liste des appels bloqués, il ne constitue pas une politique exhaustive.
    const LOAD: u16 = 0x20; const JEQ: u16 = 0x15; const JSET: u16 = 0x45; const RET: u16 = 0x06;
    const ALLOW: u32 = 0x7fff0000; const KILL: u32 = 0x80000000; const ERRNO: u32 = 0x00050000;
    fn op(code: u16, jt: u8, jf: u8, k: u32) -> libc::sock_filter { libc::sock_filter { code, jt, jf, k } }
    let denied = [libc::SYS_socket, libc::SYS_socketpair, libc::SYS_connect, libc::SYS_bind,
        libc::SYS_listen, libc::SYS_accept, libc::SYS_accept4, libc::SYS_sendto, libc::SYS_sendmsg,
        libc::SYS_sendmmsg, libc::SYS_recvfrom, libc::SYS_recvmsg, libc::SYS_recvmmsg,
        libc::SYS_io_uring_setup, libc::SYS_io_uring_enter, libc::SYS_io_uring_register,
        libc::SYS_clone, libc::SYS_clone3, libc::SYS_fork, libc::SYS_vfork,
        libc::SYS_unshare, libc::SYS_setns, libc::SYS_truncate, libc::SYS_ftruncate, libc::SYS_ptrace, libc::SYS_process_vm_readv,
        libc::SYS_process_vm_writev, libc::SYS_kill, libc::SYS_tkill, libc::SYS_tgkill];
    let mut filters = vec![op(LOAD,0,0,4), op(JEQ,1,0,0xc000003e), op(RET,0,0,KILL),
                           op(LOAD,0,0,0), op(JSET,0,1,0x40000000), op(RET,0,0,KILL)];
    for nr in denied { filters.push(op(JEQ,0,1,nr as u32)); filters.push(op(RET,0,0,ERRNO | libc::EPERM as u32)); }
    filters.push(op(RET,0,0,ALLOW));
    let program = libc::sock_fprog { len: filters.len() as u16, filter: filters.as_mut_ptr() };
    if unsafe { libc::prctl(libc::PR_SET_NO_NEW_PRIVS,1,0,0,0) } != 0 { return Err(io::Error::last_os_error()); }
    if unsafe { libc::prctl(libc::PR_SET_SECCOMP,libc::SECCOMP_MODE_FILTER,&program) } != 0 { return Err(io::Error::last_os_error()); }
    Ok(())
}
