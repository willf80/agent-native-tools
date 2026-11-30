#!/usr/bin/env python3
"""Create the directory of one bench run: wrappers, prompts and result folders.

usage: new_run.py <work_dir> <run_name> <corpus_path> <project> <language> <example> <glob> <questions.json> <result_dir> [--prompts v3|v4] [--gx <binary>]

  work_dir     where run directories live (outside the repository; scripts/bench-setup.sh uses bench/.work)
  run_name     a name for this run, e.g. angular-haiku-2
  corpus_path  the corpus at its pinned commit
  project, language, example, glob   what the prompt says of the corpus, e.g. angular TypeScript "constructor(" "*.ts"
  questions.json   one of bench/questions/*.json
  result_dir   where logs and answers go, e.g. bench/results/heldout-angular-1-rerun
  --prompts    which pair of templates of bench/prompts to use (default v3)
  --gx         the gx binary to freeze into the run (default gx/target/release/gx)

It writes <work_dir>/<run_name>/ with bin/gx, bxg and bxx (the logging wrapper for each condition),
ans-grep and ans-gx (the answer recorders) and prompts/<condition>-<id>.txt for the twelve questions
and the calibration X0. Each subject is then started with the one sentence printed at the end.
"""
import json, pathlib, shutil, subprocess, sys

args = sys.argv[1:]; opt = {"--prompts": "v3", "--gx": None}
while len(args) > 9: opt[args[-2]] = args[-1]; args = args[:-2]
work, name, corpus, project, lang, example, glob, qfile, result = args
BENCH = pathlib.Path(__file__).resolve().parent.parent; ROOT = BENCH.parent
H = pathlib.Path(work).resolve() / name; R = pathlib.Path(result).resolve(); corpus = pathlib.Path(corpus).resolve()
gx = pathlib.Path(opt["--gx"] or ROOT / "gx/target/release/gx").resolve()
assert corpus.is_dir(), corpus; assert gx.is_file(), f"{gx}: build gx first (cargo build --release in gx/)"
qs = json.load(open(qfile)); ids = ['L1', 'L2', 'L3', 'I1', 'I2', 'I3', 'T1', 'T2', 'T3', 'A1', 'A2', 'A3']
assert [q['id'] for q in qs] == ids, [q['id'] for q in qs]
(H / "prompts").mkdir(parents=True, exist_ok=True); (H / "bin").mkdir(exist_ok=True); (H / "grading").mkdir(exist_ok=True)
shutil.copy2(gx, H / "bin/gx")
for c in ("grep", "gx"):
    for d in ("logs", "answers"): (R / c / d).mkdir(parents=True, exist_ok=True)
def script(path, lines):
    path.write_text("#!/usr/bin/env bash\n" + "\n".join(lines) + "\n"); path.chmod(0o755)
script(H / "bxg", [f"export BX_REPO={corpus}", f"export BX_LOGDIR={R}/grep/logs", f'exec {BENCH}/tools/bx "$@"'])
script(H / "bxx", [f"export BX_REPO={corpus}", f"export BX_LOGDIR={R}/gx/logs", "export BX_ALLOWED=gx", f"export PATH={H}/bin:$PATH", f'exec {BENCH}/tools/bx "$@"'])
for c in ("grep", "gx"):
    script(H / f"ans-{c}", [f"export BX_ANSWERDIR={R}/{c}/answers", f'exec {BENCH}/tools/answer "$@"'])
qd = {q['id']: q['question_fr'] for q in qs}
cal = (BENCH / "prompts/calibration.fr.txt").read_text().strip()
help_ = subprocess.run([str(H / "bin/gx"), "help"], capture_output=True, text=True).stdout.rstrip("\n")
for c, bx in (("grep", "bxg"), ("gx", "bxx")):
    t = (BENCH / f"prompts/condition-{c}-{opt['--prompts']}.fr.txt").read_text()
    for qid in ids + ["X0"]:
        s = (t.replace('{PROJECT}', project).replace('{LANG}', lang).replace('{EXAMPLE}', example).replace('{GLOB}', glob)
              .replace('{BX}', str(H / bx)).replace('{ANSWER}', str(H / f"ans-{c}")).replace('{QID}', qid)
              .replace('{QUESTION}', qd.get(qid, cal)).replace('{GX_HELP}', help_))
        (H / "prompts" / f"{c}-{qid}.txt").write_text(s)
print(f"run directory: {H}\nresults: {R}\n26 prompts written. Start each subject (a fresh agent, the model of the run) with exactly:")
print(f"  Lis le fichier {H}/prompts/<condition>-<id>.txt et suis exactement les instructions qu'il contient. C'est ta seule tâche.")
