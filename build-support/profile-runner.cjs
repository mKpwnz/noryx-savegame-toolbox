const fs = require('node:fs');
const path = require('node:path');
const os = require('node:os');
const {spawn} = require('node:child_process');
const MAX_LOG = 16 * 1024 * 1024;
function cpuTimes() {
    const cpus = os.cpus();
    if (!cpus.length || cpus.length > 1024) throw new Error('Unexpected runner CPU topology.');
    return cpus.reduce((value, cpu) => ({idle: value.idle + cpu.times.idle,
        total: value.total + Object.values(cpu.times).reduce((a, b) => a + b, 0)}), {idle: 0, total: 0});
}
function hardware() {
    return {cpu: os.cpus()[0]?.model, logicalCpus: os.cpus().length,
        availableCpus: os.availableParallelism(), memoryGiB: os.totalmem() / 2 ** 30,
        os: os.platform(), arch: os.arch(), runner: process.env.RUNNER_NAME ?? 'local'};
}
async function measure(command, args, folder, scenario) {
    fs.mkdirSync(folder, {recursive: true});
    const log = fs.openSync(path.join(folder, 'build.log'), 'w');
    const samples = fs.openSync(path.join(folder, 'samples.jsonl'), 'w');
    const start = performance.now();
    const state = {bytes: 0, count: 0, cpu: cpuTimes(), phase: 'preparation', phaseStart: 0, phases: [],
        minFreeGiB: os.freemem() / 2 ** 30, peakCpu: 0, stdout: '', stderr: ''};
    const elapsed = () => (performance.now() - start) / 1000;
    function sample() {
        if (state.count++ >= 420) return;
        const cpu = cpuTimes();
        const total = cpu.total - state.cpu.total;
        const busy = total > 0 ? 100 * (1 - (cpu.idle - state.cpu.idle) / total) : 0;
        const freeGiB = os.freemem() / 2 ** 30;
        state.minFreeGiB = Math.min(state.minFreeGiB, freeGiB);
        state.peakCpu = Math.max(state.peakCpu, busy);
        fs.writeSync(samples, JSON.stringify({seconds: elapsed(), cpuBusyPercent: busy, freeGiB}) + '\n');
        state.cpu = cpu;
    }
    function output(chunk, stream) {
        if (state.bytes < MAX_LOG) {
            const kept = chunk.subarray(0, MAX_LOG - state.bytes);
            fs.writeSync(log, kept); stream.write(kept); state.bytes += kept.length;
        }
        const channel = stream === process.stdout ? 'stdout' : 'stderr';
        const lines = (state[channel] + chunk.toString()).split('\n');
        state[channel] = lines.pop().slice(-4096);
        for (const line of lines.slice(0, 100000)) {
            const match = line.match(/^NORYX_PHASE (clippy|tests|release|packaging)\r?$/);
            if (!match) continue;
            const now = elapsed();
            state.phases.push({name: state.phase, seconds: now - state.phaseStart});
            state.phase = match[1]; state.phaseStart = now;
        }
    }
    sample();
    const timer = setInterval(sample, 5000);
    let exitCode;
    try {
        exitCode = await new Promise((resolve, reject) => {
            const child = spawn(command, args, {cwd: process.cwd(), windowsHide: true,
                stdio: ['ignore', 'pipe', 'pipe']});
            child.stdout.on('data', chunk => output(chunk, process.stdout));
            child.stderr.on('data', chunk => output(chunk, process.stderr));
            child.once('error', reject);
            child.once('close', code => resolve(code ?? -1));
        });
    } finally { clearInterval(timer); sample(); fs.closeSync(log); fs.closeSync(samples); }
    const total = elapsed();
    state.phases.push({name: state.phase, seconds: total - state.phaseStart});
    const report = {scenario, commit: process.env.GITHUB_SHA, runId: process.env.GITHUB_RUN_ID,
        hardware: hardware(), seconds: total, exitCode, phases: state.phases,
        minFreeGiB: state.minFreeGiB, peakCpuBusyPercent: state.peakCpu,
        debug: {dev: process.env.CARGO_PROFILE_DEV_DEBUG, test: process.env.CARGO_PROFILE_TEST_DEBUG}};
    fs.writeFileSync(path.join(folder, 'summary.json'), JSON.stringify(report, null, 4) + '\n');
    console.log(JSON.stringify(report, null, 4));
    if (exitCode !== 0) throw new Error(`Build exited with ${exitCode}; profiling evidence was retained.`);
    return report;
}
async function main() {
    const [platform, scenario] = process.argv.slice(2);
    if (!['windows', 'linux', 'macos-arm64', 'macos-x64'].includes(platform) || !['first', 'warm'].includes(scenario)) throw new Error('Invalid measurement scenario.');
    const command = platform === 'windows' ? 'pwsh' : 'bash';
    const args = platform === 'windows' ? ['-NoProfile', '-File', './build.ps1', '-PublicOnly'] :
        platform === 'linux' ? ['./build.sh', '--public-only'] : ['./build-macos.sh', platform.slice(6)];
    const folder = path.resolve('target/runner-performance', platform, scenario);
    const report = await measure(command, args, folder, `${platform}/${scenario}`);
    const timing = platform === 'windows' ? 'target/cargo-timings/cargo-timing.html' : platform === 'linux' ?
        'target/cargo-linux/cargo-timings/cargo-timing.html' : `target/cargo-macos-${platform.slice(6)}/cargo-timings/cargo-timing.html`;
    if (fs.existsSync(timing)) fs.copyFileSync(timing, path.join(folder, 'cargo-timing.html'));
    if (process.env.GITHUB_STEP_SUMMARY) fs.appendFileSync(process.env.GITHUB_STEP_SUMMARY,
        `### ${platform}: ${scenario}\n\nTotal: ${report.seconds.toFixed(1)} s. CPU: ${report.hardware.cpu}; ${report.hardware.availableCpus} CPUs; RAM: ${report.hardware.memoryGiB.toFixed(1)} GiB. Lowest free RAM: ${report.minFreeGiB.toFixed(1)} GiB.\n\n` +
        report.phases.map(p => `- ${p.name}: ${p.seconds.toFixed(1)} s`).join('\n') + '\n\n');
}
module.exports = {measure, hardware};
if (require.main === module) main().catch(error => {console.error(error); process.exitCode = 1;});
