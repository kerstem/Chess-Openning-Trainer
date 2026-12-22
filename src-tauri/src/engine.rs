//src-tauri/src/engine.rs
use serde::Serialize;
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

pub struct EngineProcess {
    pub child: Child,
    pub stdin: ChildStdin,
    pub stdout: BufReader<ChildStdout>,
}

#[derive(Debug, Serialize, Clone)]
pub struct EvalResult {
    pub best_move: String,
    pub score_cp: Option<i32>,
    pub mate_in: Option<i32>,
}

pub fn spawn_engine(
    path: &str,
    hash_mb: u32,
    threads: u32,
) -> Result<(EngineProcess, String), String> {
    let mut child = Command::new(path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("Не удалось запустить Stockfish: {e}"))?;

    let stdin = child.stdin.take().ok_or("Нет stdin")?;
    let stdout = child.stdout.take().ok_or("Нет stdout")?;
    let mut proc = EngineProcess {
        child,
        stdin,
        stdout: BufReader::new(stdout),
    };

    writeln!(proc.stdin, "uci").map_err(|e| e.to_string())?;
    proc.stdin.flush().ok();

    let mut version = String::new();
    let mut line = String::new();
    loop {
        line.clear();
        if proc
            .stdout
            .read_line(&mut line)
            .map_err(|e| e.to_string())?
            == 0
        {
            return Err("Движок закрыл stdout".into());
        }
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("id name ") {
            version = rest.to_string();
        }
        if trimmed == "uciok" {
            break;
        }
    }

    writeln!(proc.stdin, "setoption name Hash value {hash_mb}").ok();
    writeln!(proc.stdin, "setoption name Threads value {threads}").ok();
    writeln!(proc.stdin, "isready").ok();
    proc.stdin.flush().ok();

    loop {
        line.clear();
        if proc
            .stdout
            .read_line(&mut line)
            .map_err(|e| e.to_string())?
            == 0
        {
            return Err("Движок закрыл stdout".into());
        }
        if line.trim() == "readyok" {
            break;
        }
    }

    Ok((proc, version))
}

pub fn kill_engine(proc: &mut EngineProcess) {
    let _ = writeln!(proc.stdin, "quit");
    let _ = proc.stdin.flush();
    std::thread::sleep(std::time::Duration::from_millis(50));
    let _ = proc.child.kill();
    let _ = proc.child.wait();
}

pub fn analyze(proc: &mut EngineProcess, fen: &str, depth: u32) -> Result<EvalResult, String> {
    writeln!(proc.stdin, "setoption name MultiPV value 1").map_err(|e| e.to_string())?;
    writeln!(proc.stdin, "position fen {fen}").map_err(|e| e.to_string())?;
    writeln!(proc.stdin, "go depth {depth}").map_err(|e| e.to_string())?;
    proc.stdin.flush().ok();

    let mut score_cp: Option<i32> = None;
    let mut mate_in: Option<i32> = None;
    let mut line = String::new();

    let best_move = loop {
        line.clear();
        if proc
            .stdout
            .read_line(&mut line)
            .map_err(|e| e.to_string())?
            == 0
        {
            return Err("Движок закрыл stdout во время анализа".into());
        }
        let trimmed = line.trim();

        if let Some((cp, mate)) = parse_score(trimmed) {
            score_cp = cp;
            mate_in = mate;
        }

        if let Some(rest) = trimmed.strip_prefix("bestmove ") {
            break rest.split_whitespace().next().unwrap_or("").to_string();
        }
    };

    Ok(EvalResult {
        best_move,
        score_cp,
        mate_in,
    })
}

fn parse_score(line: &str) -> Option<(Option<i32>, Option<i32>)> {
    let tokens: Vec<&str> = line.split_whitespace().collect();
    let mut i = 0;
    while i < tokens.len() {
        if tokens[i] == "score" && i + 2 < tokens.len() {
            let kind = tokens[i + 1];
            let val: i32 = tokens[i + 2].parse().ok()?;
            return match kind {
                "cp" => Some((Some(val), None)),
                "mate" => Some((None, Some(val))),
                _ => None,
            };
        }
        i += 1;
    }
    None
}
